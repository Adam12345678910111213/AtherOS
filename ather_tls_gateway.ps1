Add-Type -AssemblyName System.Drawing
$listener = [System.Net.Sockets.TcpListener]::new([System.Net.IPAddress]::Loopback, 5555)
$listener.Start()
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12 -bor [Net.SecurityProtocolType]::Tls13

$client = $listener.AcceptTcpClient()
$stream = $client.GetStream()
$reader = New-Object System.IO.StreamReader($stream, [System.Text.Encoding]::ASCII)

while ($client.Connected) {
    $line = $reader.ReadLine()
    if ($null -eq $line) { break }
    if (-not $line.StartsWith("YT_REQ:")) { continue }

    $rawParam = $line.Substring(7).Trim()
    $videoId = ""
    $query = ""
    if ($rawParam -match "watch:([a-zA-Z0-9_-]{11})") {
        $videoId = $matches[1]
    } else {
        $query = $rawParam
    }

    try {
        $wc = New-Object System.Net.WebClient
        $wc.Encoding = [System.Text.Encoding]::UTF8
        $wc.Headers.Add("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
        $wc.Headers.Add("Accept-Language", "en-US,en;q=0.9")
        $wc.Headers.Add("Cookie", "SOCS=CAI; PREF=hl=en&gl=US")

        $sb = New-Object System.Text.StringBuilder
        [void]$sb.Append("<style>background-color: #0F0F0F; color: #FFFFFF;</style>")
        [void]$sb.Append("<script>console.log('AtherPlayer Video Stream Active');</script>")

        if ($videoId -ne "") {
            $watchUrl = "https://www.youtube.com" + "/watch?v=" + $videoId
            $watchHtml = $wc.DownloadString($watchUrl)
            $vTitle = "YouTube Video"
            $vAuthor = "Creator"
            $vViews = "Live HD"
            if ($watchHtml -match '"title":"([^"\\]{3,70})"') { $vTitle = $matches[1] }
            if ($watchHtml -match '"author":"([^"\\]{2,35})"') { $vAuthor = $matches[1] }
            if ($watchHtml -match '"viewCount":"([0-9]+)"') { $vViews = "$([int64]$matches[1]) views" }

            $safeT = [regex]::Replace($vTitle, '[^\x20-\x7E]', '')
            $safeA = [regex]::Replace($vAuthor, '[^\x20-\x7E]', '')

            # Stiahnutie realneho obrazku videa z https://ytimg.com a konverzia na 120x68 RGB hex pixely pre jadro
            $hexPixels = New-Object System.Text.StringBuilder
            try {
                $thumbUrl = "https://ytimg.com" + "/vi/" + $videoId + "/mqdefault.jpg"
                $imgBytes = $wc.DownloadData($thumbUrl)
                $ms = New-Object System.IO.MemoryStream(,$imgBytes)
                $bmp = New-Object System.Drawing.Bitmap($ms)
                $small = New-Object System.Drawing.Bitmap($bmp, 120, 68)
                for ($py = 0; $py -lt 68; $py++) {
                    for ($px = 0; $px -lt 120; $px++) {
                        $c = $small.GetPixel($px, $py)
                        [void]$hexPixels.AppendFormat("{0:X2}{1:X2}{2:X2}", $c.R, $c.G, $c.B)
                    }
                }
                $small.Dispose()
                $bmp.Dispose()
                $ms.Dispose()
            } catch {}

            [void]$sb.Append("<player>$($hexPixels.ToString())</player>")
            [void]$sb.Append("<h1>$safeT</h1>")
            [void]$sb.Append("<p>Channel: <b>$safeA</b> | $vViews</p>")
            [void]$sb.Append("<p><a href='youtube.com'>&lt;- Back to Video Feed</a></p>")
        } else {
            $searchTerm = if ([string]::IsNullOrWhiteSpace($query)) { "music gaming news 2026" } else { $query }
            $ytUrl = "https://www.youtube.com" + "/results?search_query=" + [Uri]::EscapeDataString($searchTerm)
            $rawHtml = $wc.DownloadString($ytUrl)

            $videoMatches = [regex]::Matches($rawHtml, '"videoRenderer":\{"videoId":"([a-zA-Z0-9_-]{11})".*?"title":\{"runs":\[\{"text":"([^"\\]{4,68})"')
            $ownerMatches = [regex]::Matches($rawHtml, '"ownerText":\{"runs":\[\{"text":"([^"\\]{2,35})"')

            if ([string]::IsNullOrWhiteSpace($query)) {
                [void]$sb.Append("<h1>YouTube - Click a Video to Watch</h1>")
                [void]$sb.Append("<p>Search: type <b>https://youtube.com</b> in bar:</p>")
            } else {
                [void]$sb.Append("<h1>Search: $query</h1>")
                [void]$sb.Append("<p><a href='youtube.com'>&lt;- Back to Home</a></p>")
            }

            $count = 0
            $seen = @{}
            for ($i = 0; $i -lt $videoMatches.Count -and $count -lt 8; $i++) {
                $vid = $videoMatches[$i].Groups[1].Value
                $t = $videoMatches[$i].Groups[2].Value
                if ($seen.ContainsKey($vid)) { continue }
                $seen[$vid] = $true
                $author = if ($i -lt $ownerMatches.Count) { $ownerMatches[$i].Groups[1].Value } else { "YouTube" }
                $safeT = [regex]::Replace($t, '[^\x20-\x7E]', '')
                $safeA = [regex]::Replace($author, '[^\x20-\x7E]', '')
                if ($safeT.Length -gt 3) {
                    $linkTarget = "watch:" + $vid
                    [void]$sb.Append("<li><a href='$linkTarget'>$safeT</a> - <b>$safeA</b></li>")
                    $count++
                }
            }
        }

        $htmlOut = $sb.ToString().Replace("`r", " ").Replace("`n", " ") + "`n"
        $outBytes = [System.Text.Encoding]::ASCII.GetBytes($htmlOut)
        $stream.Write($outBytes, 0, $outBytes.Length)
        $stream.Flush()
    } catch {
        $errOut = "<h1>YouTube Error</h1><p>Could not load video.</p>`n"
        $errBytes = [System.Text.Encoding]::ASCII.GetBytes($errOut)
        $stream.Write($errBytes, 0, $errBytes.Length)
        $stream.Flush()
    }
}