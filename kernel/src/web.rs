pub struct LinkHitbox {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
    pub href: [u8; 96],
    pub href_len: usize,
}

impl LinkHitbox {
    pub const fn empty() -> Self {
        Self { x: 0, y: 0, w: 0, h: 0, href: [0; 96], href_len: 0 }
    }
}

pub struct WebDocument {
    pub bg_color: u32,
    pub text_color: u32,
    pub link_color: u32,
    pub js_status: [u8; 96],
    pub js_status_len: usize,
    pub links: [LinkHitbox; 32],
    pub link_count: usize,
}

impl WebDocument {
    pub const fn new() -> Self {
        Self {
            bg_color: 0xF8FAFC,
            text_color: 0x0F172A,
            link_color: 0x0284C7,
            js_status: [0; 96],
            js_status_len: 0,
            links: [const { LinkHitbox::empty() }; 32],
            link_count: 0,
        }
    }
}

fn parse_css_color(val: &str) -> Option<u32> {
    let v = val.trim().trim_end_matches(';').trim();
    if let Some(hex) = v.strip_prefix('#') {
        if hex.len() == 6 {
            return u32::from_str_radix(hex, 16).ok();
        }
    }
    match v {
        "black" => Some(0x000000),
        "white" => Some(0xFFFFFF),
        "red" => Some(0xDC2626),
        "green" => Some(0x16A34A),
        "blue" => Some(0x2563EB),
        "cyan" => Some(0x0891B2),
        "yellow" => Some(0xEAB308),
        "dark" | "navy" => Some(0x0F172A),
        "gray" | "grey" => Some(0x475569),
        _ => None,
    }
}

pub fn execute_js(script: &str, doc: &mut WebDocument) {
    for line in script.split(';') {
        let stmt = line.trim();
        if stmt.is_empty() { continue; }

        if let Some(rest) = stmt.strip_prefix("document.body.style.backgroundColor") {
            if let Some(rhs) = rest.trim().strip_prefix('=') {
                let clean = rhs.trim().trim_matches(|c| c == '"' || c == '\'');
                if let Some(col) = parse_css_color(clean) {
                    doc.bg_color = col;
                }
            }
        } else if let Some(rest) = stmt.strip_prefix("document.body.style.color") {
            if let Some(rhs) = rest.trim().strip_prefix('=') {
                let clean = rhs.trim().trim_matches(|c| c == '"' || c == '\'');
                if let Some(col) = parse_css_color(clean) {
                    doc.text_color = col;
                }
            }
        } else if stmt.starts_with("console.log(") || stmt.starts_with("alert(") || stmt.starts_with("document.write(") {
            if let (Some(a), Some(b)) = (stmt.find('('), stmt.rfind(')')) {
                if b > a + 1 {
                    let msg = stmt[a + 1..b].trim().trim_matches(|c| c == '"' || c == '\'');
                    let bytes = msg.as_bytes();
                    let len = bytes.len().min(doc.js_status.len());
                    doc.js_status[..len].copy_from_slice(&bytes[..len]);
                    doc.js_status_len = len;
                }
            }
        }
    }
}

pub fn apply_css(css: &str, doc: &mut WebDocument) {
    for decl in css.split(';') {
        let d = decl.trim();
        if let Some(val) = d.strip_prefix("background-color:") {
            if let Some(c) = parse_css_color(val) { doc.bg_color = c; }
        } else if let Some(val) = d.strip_prefix("background:") {
            if let Some(c) = parse_css_color(val) { doc.bg_color = c; }
        } else if let Some(val) = d.strip_prefix("color:") {
            if let Some(c) = parse_css_color(val) { doc.text_color = c; }
        }
    }
}

pub fn extract_href(tag_content: &str, out: &mut [u8; 96]) -> usize {
    let lower_bytes = tag_content.as_bytes();
    for i in 0..lower_bytes.len().saturating_sub(5) {
        if (lower_bytes[i] == b'h' || lower_bytes[i] == b'H')
            && (lower_bytes[i + 1] == b'r' || lower_bytes[i + 1] == b'R')
            && (lower_bytes[i + 2] == b'e' || lower_bytes[i + 2] == b'E')
            && (lower_bytes[i + 3] == b'f' || lower_bytes[i + 3] == b'F')
            && lower_bytes[i + 4] == b'='
        {
            let rest = &tag_content[i + 5..].trim_start();
            let quote = rest.as_bytes().first().copied().unwrap_or(0);
            let inner = if quote == b'"' || quote == b'\'' {
                let after = &rest[1..];
                after.split(quote as char).next().unwrap_or("")
            } else {
                rest.split_whitespace().next().unwrap_or("")
            };
            let b = inner.as_bytes();
            let len = b.len().min(out.len());
            out[..len].copy_from_slice(&b[..len]);
            return len;
        }
    }
    0
}

pub fn tag_starts_with_ci(tag: &str, prefix: &str) -> bool {
    if tag.len() < prefix.len() { return false; }
    let tb = tag.as_bytes();
    let pb = prefix.as_bytes();
    for i in 0..pb.len() {
        if tb[i].to_ascii_lowercase() != pb[i].to_ascii_lowercase() {
            return false;
        }
    }
    true
}

pub fn resolve_relative_url(base_url: &str, href: &str, out: &mut [u8; 64]) -> usize {
    let clean_base = base_url.strip_prefix("http://").unwrap_or(base_url);
    let host = clean_base.split('/').next().unwrap_or("info.cern.ch");

    let mut pos = 0;
    if href.starts_with("youtube.com") || href.starts_with("watch:") || href.starts_with("search:") {
let b = href.as_bytes();
let len = b.len().min(out.len());
out[..len].copy_from_slice(&b[..len]);
return len;
}
if let Some(stripped) = href.strip_prefix("http://") {
        let b = stripped.as_bytes();
        let len = b.len().min(out.len());
        out[..len].copy_from_slice(&b[..len]);
        return len;
    }

    let hb = host.as_bytes();
    let hlen = hb.len().min(out.len());
    out[..hlen].copy_from_slice(&hb[..hlen]);
    pos += hlen;

    if !href.starts_with('/') && pos < out.len() {
        if let Some(last_slash) = clean_base.rfind('/') {
            if last_slash > host.len() {
                let dir = &clean_base[host.len()..=last_slash];
                let db = dir.as_bytes();
                let dlen = db.len().min(out.len() - pos);
                out[pos..pos + dlen].copy_from_slice(&db[..dlen]);
                pos += dlen;
            } else {
                out[pos] = b'/';
                pos += 1;
            }
        } else {
            out[pos] = b'/';
            pos += 1;
        }
    }

    let rb = href.as_bytes();
    let rlen = rb.len().min(out.len() - pos);
    out[pos..pos + rlen].copy_from_slice(&rb[..rlen]);
    pos + rlen
}