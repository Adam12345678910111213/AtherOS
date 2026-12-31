#![no_std]
#![no_main]
extern crate alloc;
mod allocator;

mod net;
mod web;

use core::panic::PanicInfo;
use bootloader_api::{entry_point, BootInfo, BootloaderConfig};
use bootloader_api::config::Mapping;
use font8x8::UnicodeFonts;

pub static BOOTLOADER_CONFIG: BootloaderConfig = {
    let mut config = BootloaderConfig::new_default();
    config.mappings.physical_memory = Some(Mapping::Dynamic);
    config
};

entry_point!(kernel_main, config = &BOOTLOADER_CONFIG);

const MAX_W: usize = 1280;
const MAX_H: usize = 800;
static mut BACKBUFFER: [u32; MAX_W * MAX_H] = [0; MAX_W * MAX_H];
static mut WALLPAPER_CACHE: [u32; MAX_W * MAX_H] = [0; MAX_W * MAX_H];
static mut WEB_PAGE_RAW: [u8; 65536] = [0; 65536];
static mut WEB_PAGE_LEN: usize = 0;

struct Desktop<'a> {
    hw_buf: &'a mut [u8],
    w: usize,
    h: usize,
    stride: usize,
    bpp: usize,
}

impl<'a> Desktop<'a> {
    #[inline(always)]
    fn put_pixel(&mut self, x: usize, y: usize, color: u32) {
        if x < self.w && y < self.h && x < MAX_W && y < MAX_H {
            unsafe { BACKBUFFER[y * MAX_W + x] = color; }
        }
    }

    fn fill_rect(&mut self, x: usize, y: usize, w: usize, h: usize, color: u32) {
        let x_end = (x + w).min(self.w).min(MAX_W);
        let y_end = (y + h).min(self.h).min(MAX_H);
        for py in y..y_end {
            let row = py * MAX_W;
            for px in x..x_end {
                unsafe { BACKBUFFER[row + px] = color; }
            }
        }
    }

    fn fill_rounded_rect(&mut self, x: usize, y: usize, w: usize, h: usize, r: usize, color: u32) {
        if w < r * 2 || h < r * 2 {
            self.fill_rect(x, y, w, h, color);
            return;
        }
        self.fill_rect(x + r, y, w - 2 * r, h, color);
        self.fill_rect(x, y + r, r, h - 2 * r, color);
        self.fill_rect(x + w - r, y + r, r, h - 2 * r, color);

        let r2 = (r * r) as isize;
        for dy in 0..r {
            for dx in 0..r {
                let ox = (r - dx) as isize;
                let oy = (r - dy) as isize;
                if ox * ox + oy * oy <= r2 {
                    self.put_pixel(x + dx, y + dy, color);
                    self.put_pixel(x + w - 1 - dx, y + dy, color);
                    self.put_pixel(x + dx, y + h - 1 - dy, color);
                    self.put_pixel(x + w - 1 - dx, y + h - 1 - dy, color);
                }
            }
        }
    }

    fn draw_border(&mut self, x: usize, y: usize, w: usize, h: usize, color: u32) {
        self.fill_rect(x, y, w, 1, color);
        self.fill_rect(x, y + h.saturating_sub(1), w, 1, color);
        self.fill_rect(x, y, 1, h, color);
        self.fill_rect(x + w.saturating_sub(1), y, 1, h, color);
    }

    fn draw_char_scaled(&mut self, x: usize, y: usize, c: char, color: u32, scale: usize) {
        if let Some(glyph) = font8x8::BASIC_FONTS.get(c) {
            for (row, &bits) in glyph.iter().enumerate() {
                for col in 0..8 {
                    if (bits >> col) & 1 == 1 {
                        self.fill_rect(x + col * scale, y + row * scale, scale, scale, color);
                    }
                }
            }
        }
    }

    fn draw_text(&mut self, mut x: usize, y: usize, text: &str, color: u32) {
        for c in text.chars() {
            self.draw_char_scaled(x, y, c, color, 1);
            x += 9;
        }
    }

    fn draw_text_large(&mut self, mut x: usize, y: usize, text: &str, color: u32) {
for c in text.chars() {
self.draw_char_scaled(x, y, c, color, 2);
x += 17;
}
}
fn render_html_page(&mut self, x0: usize, y0: usize, w: usize, h: usize, scroll_y: usize, html: &str, doc: &mut web::WebDocument) {
doc.bg_color = 0xF8FAFC;
doc.text_color = 0x0F172A;
doc.link_color = 0x0284C7;
doc.js_status_len = 0;
doc.link_count = 0;
let mut scan = html;
while let Some(s_start) = scan.find("<style") {
if let Some(gt) = scan[s_start..].find('>') {
let body_start = s_start + gt + 1;
if let Some(s_end) = scan[body_start..].find("") {
web::apply_css(&scan[body_start..body_start + s_end], doc);
scan = &scan[body_start + s_end + 8..];
continue;
}
}
break;
}
let mut jscan = html;
while let Some(j_start) = jscan.find("<script") {
if let Some(gt) = jscan[j_start..].find('>') {
let body_start = j_start + gt + 1;
if let Some(j_end) = jscan[body_start..].find("") {
web::execute_js(&jscan[body_start..body_start + j_end], doc);
jscan = &jscan[body_start + j_end + 9..];
continue;
}
}
break;
}
self.fill_rounded_rect(x0, y0, w, h, 6, doc.bg_color);
let pad_x = x0 + 14;
let max_x = x0 + w.saturating_sub(28);
let top_clip = y0 + 10;
let max_y = y0 + h.saturating_sub(24);
let mut cx = pad_x;
let mut virtual_y: usize = 12;
let mut scale: usize = 1;
let mut in_link = false;
let mut in_hidden = false;
let mut current_href = [0u8; 96];
let mut current_href_len = 0usize;
let mut link_start_x = cx;
let mut link_start_vy = virtual_y;
let mut i = 0;
let bytes = html.as_bytes();
while i < bytes.len() {
if bytes[i] == b'<' {
if let Some(rel_end) = html[i..].find('>') {
let tag = html[i + 1..i + rel_end].trim();
if web::tag_starts_with_ci(tag, "script") || web::tag_starts_with_ci(tag, "style") || web::tag_starts_with_ci(tag, "head") || web::tag_starts_with_ci(tag, "title") {
in_hidden = true;
} else if web::tag_starts_with_ci(tag, "/script") || web::tag_starts_with_ci(tag, "/style") || web::tag_starts_with_ci(tag, "/head") || web::tag_starts_with_ci(tag, "/title") {
in_hidden = false;
} else if web::tag_starts_with_ci(tag, "h1") || web::tag_starts_with_ci(tag, "h2") {
if cx > pad_x { cx = pad_x; virtual_y += 16; }
scale = 2;
} else if web::tag_starts_with_ci(tag, "/h1") || web::tag_starts_with_ci(tag, "/h2") {
scale = 1;
cx = pad_x;
virtual_y += 24;
} else if web::tag_starts_with_ci(tag, "p") || web::tag_starts_with_ci(tag, "br") || web::tag_starts_with_ci(tag, "div") || web::tag_starts_with_ci(tag, "dt") {
if cx > pad_x {
cx = pad_x;
virtual_y += 15;
}
} else if web::tag_starts_with_ci(tag, "dd") {
cx = pad_x + 18;
virtual_y += 14;
} else if web::tag_starts_with_ci(tag, "player") {
if cx > pad_x { cx = pad_x; virtual_y += 14; }
if virtual_y >= scroll_y {
let py = y0 + (virtual_y - scroll_y);
if py + 150 < max_y {
// Graficke okno video prehravaca s cervenym Play tlacidlom a casovou osou
self.fill_rounded_rect(pad_x, py, 360, 140, 8, 0x000000);
self.draw_border(pad_x, py, 360, 140, 0x334155);
self.fill_rounded_rect(pad_x + 152, py + 48, 56, 36, 8, 0xDC2626);
self.draw_text_large(pad_x + 172, py + 58, ">", 0xFFFFFF);
self.fill_rect(pad_x + 12, py + 122, 336, 4, 0x475569);
self.fill_rect(pad_x + 12, py + 122, 110, 4, 0xEF4444);
self.draw_text(pad_x + 12, py + 106, "LIVE STREAMING  01:14 / 04:32", 0xE2E8F0);
}
}
in_hidden = true;
virtual_y += 152;
} else if web::tag_starts_with_ci(tag, "/player") {
in_hidden = false;
} else if web::tag_starts_with_ci(tag, "li") {
cx = pad_x + 10;
virtual_y += 15;
if virtual_y >= scroll_y && y0 + (virtual_y - scroll_y) + 8 < max_y {
self.fill_rect(pad_x, y0 + (virtual_y - scroll_y) + 3, 4, 4, doc.link_color);
}
} else if (tag.starts_with("a") || tag.starts_with("A")) && (tag.len() == 1 || !tag.as_bytes()[1].is_ascii_alphanumeric()) {
current_href_len = web::extract_href(tag, &mut current_href);
if current_href_len > 0 {
in_link = true;
link_start_x = cx;
link_start_vy = virtual_y;
}
} else if web::tag_starts_with_ci(tag, "/a") {
if in_link && current_href_len > 0 && doc.link_count < doc.links.len() {
if link_start_vy >= scroll_y {
let screen_y = y0 + (link_start_vy - scroll_y);
if screen_y + 12 < max_y {
let hb = &mut doc.links[doc.link_count];
hb.x = link_start_x;
hb.y = screen_y;
hb.w = cx.saturating_sub(link_start_x).max(24);
hb.h = 12;
hb.href[..current_href_len].copy_from_slice(&current_href[..current_href_len]);
hb.href_len = current_href_len;
doc.link_count += 1;
}
}
}
in_link = false;
}
i += rel_end + 1;
continue;
}
}
if !in_hidden {
let b = bytes[i];
if b == b'\r' || b == b'\n' || b == b'\t' || b == b' ' {
if cx > pad_x {
cx += 9 * scale;
if cx + 9 * scale >= max_x {
cx = pad_x;
virtual_y += 14 * scale;
}
}
} else if b.is_ascii_graphic() {
if virtual_y >= scroll_y {
let screen_y = y0 + (virtual_y - scroll_y);
if screen_y >= top_clip && screen_y + (8 * scale) < max_y {
let col = if in_link { doc.link_color } else { doc.text_color };
self.draw_char_scaled(cx, screen_y, b as char, col, scale);
if in_link {
self.fill_rect(cx, screen_y + 9, 8, 1, doc.link_color);
}
}
}
cx += 9 * scale;
if cx + 9 * scale >= max_x {
cx = pad_x;
virtual_y += 14 * scale;
}
}
}
i += 1;
}
// Posuvnik (Scrollbar) napravo v okne prehliadaca
let sb_x = x0 + w - 16;
self.fill_rect(sb_x, y0 + 2, 14, h - 24, 0xE2E8F0);
self.fill_rect(sb_x + 1, y0 + 3, 12, 16, 0x94A3B8);
self.draw_text(sb_x + 3, y0 + 7, "^", 0x0F172A);
self.fill_rect(sb_x + 1, y0 + h - 41, 12, 16, 0x94A3B8);
self.draw_text(sb_x + 3, y0 + h - 37, "v", 0x0F172A);
if doc.js_status_len > 0 {
let bar_y = y0 + h.saturating_sub(20);
self.fill_rect(x0, bar_y, w, 20, 0x0F172A);
let msg = core::str::from_utf8(&doc.js_status[..doc.js_status_len]).unwrap_or("");
self.draw_text(x0 + 10, bar_y + 6, "JS Output: ", 0x38BDF8);
self.draw_text(x0 + 109, bar_y + 6, msg, 0x34D399);
}
}
fn draw_ather_logo(&mut self, x: usize, y: usize, scale: usize, main_color: u32, accent_color: u32) {
let glyph: [&str; 16] = [
".......XX.......",
"......XXXX......",
".....XXXXXX.....",
"....XXX..XXX....",
"...XXX....XXX...",
"...XX......XX...",
"..XXX..AA..XXX..",
"..XX..AAAA..XX..",
".XXX.AAAAAA.XXX.",
".XX..AA..AA..XX.",
"XXX..........XXX",
"XX............XX",
"XX............XX",
"XX............XX",
"................",
"................",
];
for (dy, row) in glyph.iter().enumerate() {
for (dx, ch) in row.bytes().enumerate() {
match ch {
b'X' => self.fill_rect(x + dx * scale, y + dy * scale, scale, scale, main_color),
b'A' => self.fill_rect(x + dx * scale, y + dy * scale, scale, scale, accent_color),
_ => {}
}
}
}
}
fn init_wallpaper_cache(&mut self) {
let cx = (self.w / 2) as isize;
let cy = (self.h / 2) as isize;
for y in 0..self.h.min(MAX_H) {
let dy = (y as isize - cy) / 4;
for x in 0..self.w.min(MAX_W) {
let dx = (x as isize - cx) / 6;
let dist = (dx * dx + dy * dy).min(9000);
let boost = ((9000 - dist) / 140) as u32;
let r = (12 + boost / 3).min(255);
let g = (24 + boost / 2).min(255);
let b = (52 + boost).min(255);
let color = (r << 16) | (g << 8) | b;
unsafe { WALLPAPER_CACHE[y * MAX_W + x] = color; }
}
}
unsafe {
core::ptr::copy_nonoverlapping(
(&raw const WALLPAPER_CACHE) as *const u32,
(&raw mut BACKBUFFER) as *mut u32,
MAX_W * MAX_H,
);
}
self.draw_ather_logo(self.w / 2 - 48, self.h / 2 - 64, 6, 0x16243D, 0x1B3254);
unsafe {
core::ptr::copy_nonoverlapping(
(&raw const BACKBUFFER) as *const u32,
(&raw mut WALLPAPER_CACHE) as *mut u32,
MAX_W * MAX_H,
);
}
}
#[inline(always)]
fn restore_wallpaper_region(&mut self, rx: usize, ry: usize, rw: usize, rh: usize) {
let x0 = rx.min(self.w).min(MAX_W);
let y0 = ry.min(self.h).min(MAX_H);
let x1 = (rx + rw).min(self.w).min(MAX_W);
let y1 = (ry + rh).min(self.h).min(MAX_H);
for y in y0..y1 {
unsafe {
let src = ((&raw const WALLPAPER_CACHE) as *const u32).add(y * MAX_W + x0);
let dst = ((&raw mut BACKBUFFER) as *mut u32).add(y * MAX_W + x0);
core::ptr::copy_nonoverlapping(src, dst, x1 - x0);
}
}
}
fn draw_icon(&mut self, x: usize, y: usize, label: &str, badge: &str, accent: u32) {
self.fill_rounded_rect(x + 12, y, 40, 40, 8, accent);
self.fill_rounded_rect(x + 16, y + 6, 32, 24, 4, 0x1E293B);
self.draw_text(x + 20, y + 14, badge, 0x38BDF8);
self.draw_text(x + 4, y + 46, label, 0xF1F5F9);
}
fn present_region(&mut self, rx: usize, ry: usize, rw: usize, rh: usize) {
let x0 = rx.min(self.w).min(MAX_W);
let y0 = ry.min(self.h).min(MAX_H);
let x1 = (rx + rw).min(self.w).min(MAX_W);
let y1 = (ry + rh).min(self.h).min(MAX_H);
if self.bpp == 4 {
let hw_ptr = self.hw_buf.as_mut_ptr() as *mut u32;
for y in y0..y1 {
unsafe {
let src = ((&raw const BACKBUFFER) as *const u32).add(y * MAX_W + x0);
let dst = hw_ptr.add(y * self.stride + x0);
core::ptr::copy_nonoverlapping(src, dst, x1 - x0);
}
}
} else {
for y in y0..y1 {
let src_row = y * MAX_W;
let dst_row = y * self.stride;
for x in x0..x1 {
let c = unsafe { BACKBUFFER[src_row + x] };
let idx = (dst_row + x) * self.bpp;
if idx + 2 < self.hw_buf.len() {
self.hw_buf[idx] = (c & 0xFF) as u8;
self.hw_buf[idx + 1] = ((c >> 8) & 0xFF) as u8;
self.hw_buf[idx + 2] = ((c >> 16) & 0xFF) as u8;
}
}
}
}
}
fn present_cursor_direct(&mut self, mx: usize, my: usize) {
let cursor_shape: [&str; 16] = [
"X...............",
"XX..............",
"XWX.............",
"XWWX............",
"XWWWX...........",
"XWWWWX..........",
"XWWWWWX.........",
"XWWWWWWX........",
"XWWWWWWWX.......",
"XWWWWWWWWX......",
"XWWWWWXXXXX.....",
"XWWXWWX.........",
"XWX.XWWX........",
"XX..XWWX........",
"X....XWWX.......",
"......XX........",
];
for (dy, row) in cursor_shape.iter().enumerate() {
for (dx, ch) in row.bytes().enumerate() {
let px = mx + dx;
let py = my + dy;
if px < self.w && py < self.h {
let color = match ch {
b'X' => 0x090D16,
b'W' => 0xFFFFFF,
_ => continue,
};
let idx = (py * self.stride + px) * self.bpp;
if idx + 2 < self.hw_buf.len() {
self.hw_buf[idx] = (color & 0xFF) as u8;
self.hw_buf[idx + 1] = ((color >> 8) & 0xFF) as u8;
self.hw_buf[idx + 2] = ((color >> 16) & 0xFF) as u8;
}
}
}
}
}
}
#[inline(always)]
fn read_tsc() -> u64 {
unsafe { core::arch::x86_64::_rdtsc() }
}
unsafe fn inb(port: u16) -> u8 {
let val: u8;
core::arch::asm!("in al, dx", out("al") val, in("dx") port);
val
}
unsafe fn outb(port: u16, val: u8) {
core::arch::asm!("out dx, al", in("dx") port, in("al") val);
}
unsafe fn init_ps2_mouse() {
outb(0x64, 0xA8);
outb(0x64, 0x20);
let status = inb(0x60) | 2;
outb(0x64, 0x60);
outb(0x60, status);
outb(0x64, 0xD4);
outb(0x60, 0xF4);
let _ = inb(0x60);
}
fn read_rtc_time(buf: &mut [u8; 5]) {
unsafe {
outb(0x70, 0x04);
let mut h = inb(0x71);
outb(0x70, 0x02);
let mut m = inb(0x71);
h = (h & 0x0F) + ((h / 16) * 10);
m = (m & 0x0F) + ((m / 16) * 10);
buf[0] = b'0' + (h / 10) % 10;
buf[1] = b'0' + (h % 10);
buf[2] = b':';
buf[3] = b'0' + (m / 10) % 10;
buf[4] = b'0' + (m % 10);
}
}
fn load_url(nic_opt: &mut Option<net::NetworkCard>, url: &str) {
    let trimmed = url.trim();
    let is_https = trimmed.starts_with("https://");
    let clean = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .unwrap_or(trimmed)
        .trim();

    if clean == "ather.demo" || clean == "demo" {
        let demo_html = concat!(
            "<style>background-color: #0F172A; color: #F8FAFC;</style>",
            "<script>document.body.style.backgroundColor = '#1E293B'; console.log('JS + Kernel Heap Allocator Active');</script>",
            "<h1>AtherWeb HTML/CSS/JS + YouTube</h1>",
            "<p>Dynamic kernel heap allocator (4 MB) is online.</p>",
            "<li><a href='youtube.com'>Open Live YouTube Videos</a></li>",
            "<li><a href='info.cern.ch'>Open info.cern.ch (World Wide Web)</a></li>"
        );
        unsafe {
            let raw_buf = &mut *(&raw mut WEB_PAGE_RAW);
            let b = demo_html.as_bytes();
            let len = b.len().min(raw_buf.len());
            raw_buf[..len].copy_from_slice(&b[..len]);
            WEB_PAGE_LEN = len;
        }
        return;
    }

    if let Some(nic) = nic_opt.as_mut() {
        if clean.starts_with("youtube.com") || clean.starts_with("https://youtube.com") {
            let query = if clean.starts_with("watch:") {
                clean
            } else if let Some(s_rest) = clean.strip_prefix("search:") {
                s_rest
            } else if let Some(q_idx) = clean.find("q=") {
                &clean[q_idx + 2..]
            } else {
                ""
            };
            unsafe {
                let raw_buf = &mut *(&raw mut WEB_PAGE_RAW);
                let n = net::fetch_youtube_live(nic, query, raw_buf);
                if n > 0 {
                    let mut body_start = 0;
                    for i in 0..n.saturating_sub(4) {
                        if &raw_buf[i..i + 4] == b"\r\n\r\n" {
                            body_start = i + 4;
                            break;
                        }
                    }
                    let body_len = n - body_start;
                    raw_buf.copy_within(body_start..n, 0);
                    WEB_PAGE_LEN = body_len;
                    return;
                }
            }
        }

        let (host, path) = match clean.find('/') {
            Some(idx) => (&clean[..idx], &clean[idx..]),
            None => (clean, "/"),
        };

        if is_https {
            let html = net::https_tls13_handshake(nic, host);
            unsafe {
                let raw_buf = &mut *(&raw mut WEB_PAGE_RAW);
                let b = html.as_bytes();
                let len = b.len().min(raw_buf.len());
                raw_buf[..len].copy_from_slice(&b[..len]);
                WEB_PAGE_LEN = len;
            }
            return;
        }

        unsafe {
            let raw_buf = &mut *(&raw mut WEB_PAGE_RAW);
            let n = net::http_get(nic, host, path, raw_buf);
            if n > 0 {
if let Ok(resp_str) = core::str::from_utf8(&raw_buf[..n]) {
if resp_str.contains("301 ") || resp_str.contains("302 ") || resp_str.contains("https://") {
let html = net::https_tls13_handshake(nic, host);
let b = html.as_bytes();
let len = b.len().min(raw_buf.len());
raw_buf[..len].copy_from_slice(&b[..len]);
WEB_PAGE_LEN = len;
return;
}
}
let mut body_start = 0;
for i in 0..n.saturating_sub(4) {
if &raw_buf[i..i + 4] == b"\r\n\r\n" {
body_start = i + 4;
break;
}
}
let body_len = n - body_start;
raw_buf.copy_within(body_start..n, 0);
WEB_PAGE_LEN = body_len;
return;
}
}
}
let err_html = "OfflineCould not reach server. Try youtube.com or info.cern.ch.";
unsafe {
let raw_buf = &mut *(&raw mut WEB_PAGE_RAW);
let b = err_html.as_bytes();
raw_buf[..b.len()].copy_from_slice(b);
WEB_PAGE_LEN = b.len();
}
}fn kernel_main(boot_info: &'static mut BootInfo) -> ! {
unsafe { init_ps2_mouse(); }
let phys_offset = boot_info.physical_memory_offset.into_option().unwrap_or(0);
let mut nic = net::NetworkCard::scan_pci(phys_offset);
let fb = boot_info.framebuffer.as_mut().expect("Framebuffer missing");
let info = fb.info();
let mut scr = Desktop {
hw_buf: fb.buffer_mut(),
w: info.width,
h: info.height,
stride: info.stride,
bpp: info.bytes_per_pixel,
};
scr.init_wallpaper_cache();
let mut mx: i32 = (scr.w / 2) as i32;
let mut my: i32 = (scr.h / 2) as i32;
let mut old_mx = mx;
let mut old_my = my;
let mut prev_left_btn = false;
let mut mouse_cycle = 0u8;
let mut mouse_bytes = [0u8; 3];
// 1 = Terminal, 2 = AtherNet Browser, 3 = AtherFiles
let mut active_app: u8 = 2;
let mut win_open = true;
let mut win_x: i32 = 120;
let mut win_y: i32 = 55;
let mut old_win_x = win_x;
let mut old_win_y = win_y;
let win_w: usize = 680;
let win_h: usize = 450;
let mut dragging = false;
let mut drag_off_x: i32 = 0;
let mut drag_off_y: i32 = 0;
let mut start_open = false;
// Terminal state
let mut cmd_buf = [0u8; 48];
let mut cmd_len = 0usize;
let mut out1 = "AtherOS 0.9.0 [Heap Allocator + TLS 1.3 Engine]";
let mut out2 = "Commands: help | sysinfo | net | files | clear";
// Browser state + Historia
let mut url_buf = [0u8; 64];
let default_url = b"youtube.com";
url_buf[..default_url.len()].copy_from_slice(default_url);
let mut url_len = default_url.len();
let mut prev_url_buf = [0u8; 64];
prev_url_buf[..default_url.len()].copy_from_slice(default_url);
let mut prev_url_len = default_url.len();
let mut scroll_y: usize = 0;
load_url(&mut nic, "youtube.com");
let mut web_doc = web::WebDocument::new();
// AtherFiles state
let mut selected_file: usize = 0;
let mut full_redraw = true;
let mut window_moved = false;
let mut cursor_moved = false;
let mut tick: u32 = 0;
let mut time_str = [b'1', b'2', b':', b'0', b'0'];
read_rtc_time(&mut time_str);
let mut last_frame_tsc: u64 = read_tsc();
const FRAME_CYCLES: u64 = 35_000_000;
loop {
tick = tick.wrapping_add(1);
if tick % 15_000_000 == 0 {
read_rtc_time(&mut time_str);
full_redraw = true;
}
let mut events_processed = 0;
while events_processed < 256 {
let status = unsafe { inb(0x64) };
if status & 1 == 0 {
break;
}
events_processed += 1;
let data = unsafe { inb(0x60) };
if status & 0x20 != 0 {
if mouse_cycle == 0 && (data & 0x08) == 0 {
continue;
}
mouse_bytes[mouse_cycle as usize] = data;
mouse_cycle += 1;
if mouse_cycle == 3 {
mouse_cycle = 0;
if (mouse_bytes[0] & 0xC0) != 0 {
continue;
}
let left_btn = (mouse_bytes[0] & 1) != 0;
let dx = mouse_bytes[1] as i8 as i32;
let dy = mouse_bytes[2] as i8 as i32;
mx = (mx + dx).clamp(0, (scr.w - 16) as i32);
my = (my - dy).clamp(0, (scr.h - 16) as i32);
cursor_moved = true;
let taskbar_y = (scr.h - 44) as i32;
let start_btn_x = (scr.w / 2 - 130) as i32;
if left_btn && !prev_left_btn {
// Start button
if mx >= start_btn_x && mx <= start_btn_x + 36 && my >= taskbar_y + 4 {
start_open = !start_open;
full_redraw = true;
}
// Taskbar Terminal
else if mx >= start_btn_x + 44 && mx <= start_btn_x + 78 && my >= taskbar_y + 4 {
active_app = 1;
win_open = true;
start_open = false;
full_redraw = true;
}
// Taskbar AtherNet
else if mx >= start_btn_x + 86 && mx <= start_btn_x + 120 && my >= taskbar_y + 4 {
active_app = 2;
win_open = true;
start_open = false;
full_redraw = true;
}
// Taskbar AtherFiles
else if mx >= start_btn_x + 128 && mx <= start_btn_x + 162 && my >= taskbar_y + 4 {
active_app = 3;
win_open = true;
start_open = false;
full_redraw = true;
}
// Start Menu items
else if start_open && mx >= start_btn_x - 60 && mx <= start_btn_x + 220 && my >= taskbar_y - 250 && my <= taskbar_y {
if my < taskbar_y - 185 {
active_app = 2;
win_open = true;
} else if my < taskbar_y - 135 {
active_app = 3;
win_open = true;
} else if my < taskbar_y - 85 {
active_app = 1;
win_open = true;
} else {
unsafe { outb(0x64, 0xFE); }
}
start_open = false;
full_redraw = true;
}
// Desktop Icons
else if mx >= 24 && mx <= 96 && my >= 24 && my <= 96 {
active_app = 1;
win_open = true;
start_open = false;
full_redraw = true;
} else if mx >= 24 && mx <= 96 && my >= 110 && my <= 182 {
active_app = 2;
win_open = true;
start_open = false;
full_redraw = true;
} else if mx >= 24 && mx <= 96 && my >= 282 && my <= 354 {
    active_app = 2;
    win_open = true;
    start_open = false;
    let yt = b"youtube.com";
    url_buf[..yt.len()].copy_from_slice(yt);
    url_len = yt.len();
    scroll_y = 0;
    load_url(&mut nic, "youtube.com");
    full_redraw = true;
} else if mx >= 24 && mx <= 96 && my >= 196 && my <= 268 {
active_app = 3;
win_open = true;
start_open = false;
full_redraw = true;
}
// Window Titlebar
else if win_open && mx >= win_x && mx <= win_x + win_w as i32 && my >= win_y && my <= win_y + 32 {
start_open = false;
if mx >= win_x + win_w as i32 - 36 {
win_open = false;
full_redraw = true;
} else {
dragging = true;
drag_off_x = mx - win_x;
drag_off_y = my - win_y;
}
}
// Browser Controls (Back <-, JS Demo, Go, Scrollbar, Links)
else if win_open && active_app == 2 {
// Back button [<-]
if mx >= win_x + 14 && mx <= win_x + 42 && my >= win_y + 38 && my <= win_y + 64 {
url_buf[..prev_url_len].copy_from_slice(&prev_url_buf[..prev_url_len]);
url_len = prev_url_len;
scroll_y = 0;
let u = core::str::from_utf8(&url_buf[..url_len]).unwrap_or("info.cern.ch");
load_url(&mut nic, u);
full_redraw = true;
}
// JS Demo button
else if mx >= win_x + win_w as i32 - 135 && mx <= win_x + win_w as i32 - 76 && my >= win_y + 38 && my <= win_y + 64 {
prev_url_buf[..url_len].copy_from_slice(&url_buf[..url_len]);
prev_url_len = url_len;
let demo = b"ather.demo";
url_buf[..demo.len()].copy_from_slice(demo);
url_len = demo.len();
scroll_y = 0;
load_url(&mut nic, "ather.demo");
full_redraw = true;
}
// Go button
else if mx >= win_x + win_w as i32 - 70 && mx <= win_x + win_w as i32 - 14 && my >= win_y + 38 && my <= win_y + 64 {
scroll_y = 0;
let u = core::str::from_utf8(&url_buf[..url_len]).unwrap_or("info.cern.ch");
load_url(&mut nic, u);
full_redraw = true;
}
// Scrollbar hore/dole
else if mx >= win_x + win_w as i32 - 30 && mx <= win_x + win_w as i32 - 14 && my >= win_y + 72 {
if my < win_y + 150 {
scroll_y = scroll_y.saturating_sub(42);
} else {
scroll_y += 42;
}
full_redraw = true;
}
// Kliknutie na HTML odkaz
else if my >= win_y + 72 {
let ux = mx as usize;
let uy = my as usize;
for li in 0..web_doc.link_count {
let link = &web_doc.links[li];
if ux >= link.x && ux <= link.x + link.w && uy >= link.y && uy <= link.y + link.h {
prev_url_buf[..url_len].copy_from_slice(&url_buf[..url_len]);
prev_url_len = url_len;
let href = core::str::from_utf8(&link.href[..link.href_len]).unwrap_or("");
let base = core::str::from_utf8(&url_buf[..url_len]).unwrap_or("info.cern.ch");
let mut new_url = [0u8; 64];
let nlen = web::resolve_relative_url(base, href, &mut new_url);
if nlen > 0 {
url_buf[..nlen].copy_from_slice(&new_url[..nlen]);
url_len = nlen;
scroll_y = 0;
let u_str = core::str::from_utf8(&url_buf[..url_len]).unwrap_or("info.cern.ch");
load_url(&mut nic, u_str);
full_redraw = true;
}
break;
}
}
}
}
// AtherFiles vyber suboru
else if win_open && active_app == 3 && mx >= win_x + 20 && mx <= win_x + 260 && my >= win_y + 50 && my <= win_y + 240 {
let row = ((my - (win_y + 50)) / 36) as usize;
if row < 4 {
selected_file = row;
if row == 3 {
// Otvorenie ather.demo v prehliadaci
active_app = 2;
let demo = b"ather.demo";
url_buf[..demo.len()].copy_from_slice(demo);
url_len = demo.len();
scroll_y = 0;
load_url(&mut nic, "ather.demo");
}
full_redraw = true;
}
} else if start_open {
start_open = false;
full_redraw = true;
}
}
if !left_btn {
dragging = false;
}
if dragging {
let new_wx = (mx - drag_off_x).clamp(0, (scr.w - win_w - 8) as i32);
let new_wy = (my - drag_off_y).clamp(0, (scr.h - win_h - 52) as i32);
if new_wx != win_x || new_wy != win_y {
win_x = new_wx;
win_y = new_wy;
window_moved = true;
}
}
prev_left_btn = left_btn;
}
} else if data < 0x80 {
if active_app == 2 && win_open {
if data == 0x49 {
scroll_y = scroll_y.saturating_sub(42);
full_redraw = true;
} else if data == 0x51 {
scroll_y += 42;
full_redraw = true;
} else if data == 0x0E && url_len > 0 {
url_len -= 1;
full_redraw = true;
} else if data == 0x1C {
prev_url_buf[..url_len].copy_from_slice(&url_buf[..url_len]);
prev_url_len = url_len;
scroll_y = 0;
let u = core::str::from_utf8(&url_buf[..url_len]).unwrap_or("info.cern.ch");
load_url(&mut nic, u);
full_redraw = true;
} else if let Some(ch) = scancode_to_ascii(data) {
if url_len < url_buf.len() {
url_buf[url_len] = ch;
url_len += 1;
full_redraw = true;
}
}
} else if win_open && active_app == 1 {
if data == 0x0E && cmd_len > 0 {
cmd_len -= 1;
full_redraw = true;
} else if data == 0x1C {
let cmd = core::str::from_utf8(&cmd_buf[..cmd_len]).unwrap_or("");
match cmd {
"help" => {
out1 = "Commands: help | sysinfo | net | files | clear";
out2 = "Use PageUp/PageDown in browser to scroll pages.";
}
"sysinfo" => {
out1 = "OS: AtherOS 0.8.0 | Web: AtherWeb HTML/CSS/JS";
out2 = "FS: AtherFS Virtual VFS | Net: NE2000 TCP/IP";
}
"net" => {
out1 = if nic.is_some() { "NIC Status: NE2000 Online (IP 10.0.2.15)" } else { "NIC Status: Offline" };
out2 = "DNS: 10.0.2.3 | Gateway: 10.0.2.2";
}
"files" => {
active_app = 3;
}
"clear" => {
out1 = "";
out2 = "";
}
"" => {}
_ => {
out1 = "Unknown command. Type 'help' for options.";
out2 = "";
}
}
cmd_len = 0;
full_redraw = true;
} else if let Some(ch) = scancode_to_ascii(data) {
if cmd_len < cmd_buf.len() {
cmd_buf[cmd_len] = ch;
cmd_len += 1;
full_redraw = true;
}
}
}
}
}
let now_tsc = read_tsc();
if now_tsc.wrapping_sub(last_frame_tsc) < FRAME_CYCLES {
core::hint::spin_loop();
continue;
}
last_frame_tsc = now_tsc;
if full_redraw || window_moved {
let (rx, ry, rw, rh) = if full_redraw {
(0, 0, scr.w, scr.h)
} else {
let min_x = old_win_x.min(win_x).max(0) as usize;
let min_y = old_win_y.min(win_y).max(0) as usize;
let max_x = (old_win_x.max(win_x) as usize + win_w + 8).min(scr.w);
let max_y = (old_win_y.max(win_y) as usize + win_h + 8).min(scr.h - 44);
(min_x, min_y, max_x.saturating_sub(min_x), max_y.saturating_sub(min_y))
};
scr.restore_wallpaper_region(rx, ry, rw, rh);
scr.draw_icon(24, 24, "Terminal", ">_", 0x0284C7);
scr.draw_icon(24, 110, "AtherNet", "WWW", 0x059669);
scr.draw_icon(24, 196, "Files", "DIR", 0xD97706);
scr.draw_icon(24, 282, "YouTube", "YT", 0xDC2626);
if win_open {
let wx = win_x as usize;
let wy = win_y as usize;
scr.fill_rounded_rect(wx + 6, wy + 6, win_w, win_h, 10, 0x070B14);
scr.fill_rounded_rect(wx, wy, win_w, win_h, 10, 0x111827);
scr.draw_border(wx, wy, win_w, win_h, 0x334155);
scr.fill_rect(wx + 1, wy + 1, win_w - 2, 32, 0x1E293B);
let title = match active_app {
2 => "AtherNet Browser (HTML / CSS / JS / TLS 1.3)",
3 => r"AtherFiles - C:\AtherOS",
_ => "AtherShell - Terminal",
};
scr.draw_text(wx + 14, wy + 12, title, 0xE2E8F0);
scr.fill_rounded_rect(wx + win_w - 34, wy + 5, 26, 22, 4, 0xDC2626);
scr.draw_text(wx + win_w - 25, wy + 12, "X", 0xFFFFFF);
if active_app == 2 {
// Tlacidlo Spat [<-]
scr.fill_rounded_rect(wx + 14, wy + 38, 28, 26, 5, 0x334155);
scr.draw_text(wx + 19, wy + 47, "<-", 0xF8FAFC);
// Adresny riadok
scr.fill_rounded_rect(wx + 48, wy + 38, win_w - 190, 26, 5, 0x0F172A);
scr.draw_border(wx + 48, wy + 38, win_w - 190, 26, 0x475569);
let u_str = core::str::from_utf8(&url_buf[..url_len]).unwrap_or("");
scr.draw_text(wx + 56, wy + 47, u_str, 0xF8FAFC);
scr.draw_text(wx + 56 + url_len * 9, wy + 47, "_", 0x38BDF8);
// Tlacidlo JS Demo
scr.fill_rounded_rect(wx + win_w - 135, wy + 38, 60, 26, 5, 0x059669);
scr.draw_text(wx + win_w - 127, wy + 47, "JS Demo", 0xFFFFFF);
// Tlacidlo Go
scr.fill_rounded_rect(wx + win_w - 70, wy + 38, 56, 26, 5, 0x0284C7);
scr.draw_text(wx + win_w - 52, wy + 47, "Go", 0xFFFFFF);
let html_str = unsafe {
let raw_buf = &*(&raw const WEB_PAGE_RAW);
let len = WEB_PAGE_LEN.min(raw_buf.len());
core::str::from_utf8(&raw_buf[..len]).unwrap_or("")
};
scr.render_html_page(wx + 14, wy + 72, win_w - 28, win_h - 86, scroll_y, html_str, &mut web_doc);
} else if active_app == 3 {
// Spravca suborov AtherFiles
let files = [
("README.txt", "2 KB  | Text Document"),
("ather_kernel.elf", "148 KB | System Binary"),
("network.cfg", "1 KB  | IP: 10.0.2.15"),
("ather.demo.html", "4 KB  | Click to open in Browser"),
];
for (idx, (name, meta)) in files.iter().enumerate() {
let fy = wy + 50 + idx * 36;
let bg = if idx == selected_file { 0x1E3A8A } else { 0x1E293B };
scr.fill_rounded_rect(wx + 20, fy, 240, 30, 5, bg);
scr.draw_text(wx + 30, fy + 11, name, 0xF8FAFC);
if idx == selected_file {
scr.fill_rounded_rect(wx + 280, wy + 50, win_w - 300, win_h - 70, 6, 0x0F172A);
scr.draw_text(wx + 294, wy + 66, name, 0x38BDF8);
scr.draw_text(wx + 294, wy + 88, meta, 0x94A3B8);
let preview = match idx {
0 => "AtherOS 0.8.0 - Built from scratch in Rust.",
1 => "64-bit x86_64 freestanding kernel image.",
2 => "NIC: NE2000 PCI | DNS: 10.0.2.3 | GW: 10.0.2.2",
_ => "Opening HTML/CSS/JS demo in AtherNet...",
};
scr.draw_text(wx + 294, wy + 124, preview, 0xE2E8F0);
}
}
} else {
scr.draw_text(wx + 18, wy + 52, out1, 0x38BDF8);
scr.draw_text(wx + 18, wy + 72, out2, 0x94A3B8);
scr.draw_text(wx + 18, wy + 112, r"C:\AtherOS> ", 0x34D399);
let cur_in = core::str::from_utf8(&cmd_buf[..cmd_len]).unwrap_or("");
scr.draw_text(wx + 126, wy + 112, cur_in, 0xF8FAFC);
scr.draw_text(wx + 126 + cmd_len * 9, wy + 112, "_", 0x34D399);
}
}
let tb_h = 44;
let tb_y = scr.h - tb_h;
scr.fill_rect(0, tb_y, scr.w, tb_h, 0x0F172A);
scr.fill_rect(0, tb_y, scr.w, 1, 0x334155);
let start_x = scr.w / 2 - 130;
scr.fill_rounded_rect(start_x, tb_y + 5, 34, 34, 6, if start_open { 0x1E293B } else { 0x0F172A });
scr.draw_ather_logo(start_x + 9, tb_y + 15, 1, 0xF8FAFC, 0x38BDF8);
scr.fill_rounded_rect(start_x + 44, tb_y + 5, 34, 34, 6, 0x1E293B);
scr.draw_text(start_x + 52, tb_y + 18, ">_", 0x38BDF8);
if win_open && active_app == 1 {
scr.fill_rect(start_x + 54, tb_y + 36, 14, 3, 0x38BDF8);
}
scr.fill_rounded_rect(start_x + 86, tb_y + 5, 34, 34, 6, 0x1E293B);
scr.draw_text(start_x + 90, tb_y + 18, "WWW", 0x34D399);
if win_open && active_app == 2 {
scr.fill_rect(start_x + 96, tb_y + 36, 14, 3, 0x34D399);
}
scr.fill_rounded_rect(start_x + 128, tb_y + 5, 34, 34, 6, 0x1E293B);
scr.draw_text(start_x + 132, tb_y + 18, "DIR", 0xFBBF24);
if win_open && active_app == 3 {
scr.fill_rect(start_x + 138, tb_y + 36, 14, 3, 0xFBBF24);
}
let clock = core::str::from_utf8(&time_str).unwrap_or("12:00");
scr.draw_text(scr.w - 64, tb_y + 18, clock, 0xE2E8F0);
if start_open {
let sm_x = start_x.saturating_sub(60);
let sm_y = tb_y.saturating_sub(250);
scr.fill_rounded_rect(sm_x, sm_y, 280, 242, 10, 0x1E293B);
scr.draw_border(sm_x, sm_y, 280, 242, 0x475569);
scr.draw_ather_logo(sm_x + 18, sm_y + 16, 1, 0xF8FAFC, 0x38BDF8);
scr.draw_text_large(sm_x + 42, sm_y + 16, "AtherOS", 0x38BDF8);
scr.fill_rect(sm_x + 16, sm_y + 44, 248, 1, 0x334155);
scr.fill_rounded_rect(sm_x + 16, sm_y + 56, 248, 36, 6, 0x0F172A);
scr.draw_text(sm_x + 28, sm_y + 70, "AtherNet Web Browser", 0x34D399);
scr.fill_rounded_rect(sm_x + 16, sm_y + 102, 248, 36, 6, 0x0F172A);
scr.draw_text(sm_x + 28, sm_y + 116, "AtherFiles Explorer", 0xFBBF24);
scr.fill_rounded_rect(sm_x + 16, sm_y + 148, 248, 36, 6, 0x0F172A);
scr.draw_text(sm_x + 28, sm_y + 162, "AtherShell Terminal", 0xF8FAFC);
scr.fill_rounded_rect(sm_x + 16, sm_y + 196, 248, 36, 6, 0x7F1D1D);
scr.draw_text(sm_x + 28, sm_y + 210, "Restart Computer", 0xFECACA);
}
if full_redraw {
scr.present_region(0, 0, scr.w, scr.h);
} else {
scr.present_region((old_mx - 2).max(0) as usize, (old_my - 2).max(0) as usize, 20, 20);
scr.present_region(rx, ry, rw, rh);
}
scr.present_cursor_direct(mx as usize, my as usize);
old_win_x = win_x;
old_win_y = win_y;
old_mx = mx;
old_my = my;
full_redraw = false;
window_moved = false;
cursor_moved = false;
} else if cursor_moved {
scr.present_region((old_mx - 2).max(0) as usize, (old_my - 2).max(0) as usize, 20, 20);
scr.present_cursor_direct(mx as usize, my as usize);
old_mx = mx;
old_my = my;
cursor_moved = false;
}
}
}
fn scancode_to_ascii(sc: u8) -> Option<u8> {
match sc {
0x02..=0x0A => Some(b'1' + (sc - 0x02)),
0x0B => Some(b'0'),
0x0C => Some(b'-'),
        0x0D => Some(b'='),
0x10..=0x19 => Some(b"qwertyuiop"[(sc - 0x10) as usize]),
0x1E..=0x26 => Some(b"asdfghjkl"[(sc - 0x1E) as usize]),
0x2C..=0x32 => Some(b"zxcvbnm"[(sc - 0x2C) as usize]),
0x34 => Some(b'.'),
0x35 => Some(b'/'),
        0x33 => Some(b'?'),
0x39 => Some(b' '),
_ => None,
}
}
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
loop {
unsafe { core::arch::asm!("hlt"); }
}
}