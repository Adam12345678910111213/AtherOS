$ErrorActionPreference = "Stop"

Get-NetTCPConnection -LocalPort 5555 -ErrorAction SilentlyContinue | ForEach-Object {
    Stop-Process -Id $_.OwningProcess -Force -ErrorAction SilentlyContinue
}

$gwJob = Start-Process powershell -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$PSScriptRoot\ather_tls_gateway.ps1`"" -WindowStyle Hidden -PassThru
Start-Sleep -Milliseconds 300

try {
    Set-Location "$PSScriptRoot\kernel"
    cargo build --release
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    Set-Location "$PSScriptRoot\boot"
    cargo run --target x86_64-pc-windows-msvc
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    Set-Location $PSScriptRoot
    & "C:\Program Files\qemu\qemu-system-x86_64.exe" -m 512M -vga std -global VGA.vgamem_mb=64 -serial tcp:127.0.0.1:5555 -netdev user,id=net0 -device ne2k_pci,netdev=net0 -drive format=raw,file=atheros-bios.img
} finally {
    if ($gwJob -and !$gwJob.HasExited) {
        Stop-Process -Id $gwJob.Id -Force -ErrorAction SilentlyContinue
    }
}