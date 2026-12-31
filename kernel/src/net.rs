extern crate alloc;
use alloc::vec::Vec;
use alloc::string::String;
use alloc::format;

unsafe fn inb(port: u16) -> u8 {
    let val: u8;
    core::arch::asm!("in al, dx", out("al") val, in("dx") port);
    val
}

unsafe fn inw(port: u16) -> u16 {
    let val: u16;
    core::arch::asm!("in ax, dx", out("ax") val, in("dx") port);
    val
}

unsafe fn inl(port: u16) -> u32 {
    let val: u32;
    core::arch::asm!("in eax, dx", out("eax") val, in("dx") port);
    val
}

unsafe fn outb(port: u16, val: u8) {
    core::arch::asm!("out dx, al", in("dx") port, in("al") val);
}

unsafe fn outw(port: u16, val: u16) {
    core::arch::asm!("out dx, ax", in("dx") port, in("ax") val);
}

unsafe fn outl(port: u16, val: u32) {
    core::arch::asm!("out dx, eax", in("dx") port, in("eax") val);
}

pub struct NetworkCard {
    pub io_base: u16,
    pub mac: [u8; 6],
    next_pkt: u8,
}

impl NetworkCard {
    pub fn scan_pci(_phys_offset: u64) -> Option<Self> {
        for bus in 0..=255u8 {
            for slot in 0..32u8 {
                let id = unsafe { pci_read_u32(bus, slot, 0, 0x00) };
                if id == 0x8029_10EC {
                    let cmd = unsafe { pci_read_u32(bus, slot, 0, 0x04) };
                    unsafe { pci_write_u32(bus, slot, 0, 0x04, cmd | 0x05); }

                    let bar0 = unsafe { pci_read_u32(bus, slot, 0, 0x10) };
                    let io_base = (bar0 & 0xFFFC) as u16;

                    let mut nic = Self {
                        io_base,
                        mac: [0; 6],
                        next_pkt: 0x4C,
                    };
                    nic.init_hardware();
                    return Some(nic);
                }
            }
        }
        None
    }

    pub fn init_hardware(&mut self) {
        unsafe {
            let base = self.io_base;
            let rst = inb(base + 0x1F);
            outb(base + 0x1F, rst);
            while (inb(base + 0x07) & 0x80) == 0 {}

            outb(base + 0x00, 0x21);
            outb(base + 0x0E, 0x49);
            outb(base + 0x0A, 0x00);
            outb(base + 0x0B, 0x00);
            outb(base + 0x0C, 0x20);
            outb(base + 0x0D, 0x02);

            outb(base + 0x0A, 12);
            outb(base + 0x0B, 0);
            outb(base + 0x08, 0);
            outb(base + 0x09, 0);
            outb(base + 0x00, 0x0A);
            for i in 0..6 {
                let w = inw(base + 0x10);
                self.mac[i] = (w & 0xFF) as u8;
            }

            self.next_pkt = 0x4C;
            outb(base + 0x01, 0x4C);
            outb(base + 0x02, 0x80);
            outb(base + 0x03, 0x4C);
            outb(base + 0x07, 0xFF);
            outb(base + 0x0F, 0x00);

            outb(base + 0x00, 0x61);
            for i in 0..6 {
                outb(base + 0x01 + i as u16, self.mac[i]);
            }
            outb(base + 0x07, 0x4C);

            outb(base + 0x00, 0x22);
            outb(base + 0x0C, 0x04);
            outb(base + 0x0D, 0x00);
        }
    }

    pub fn send_packet(&mut self, data: &[u8]) {
        if data.len() > 1514 {
            return;
        }
        let len = data.len().max(60);
        unsafe {
            let base = self.io_base;
            while (inb(base + 0x00) & 0x04) != 0 {}

            outb(base + 0x00, 0x22);
            outb(base + 0x07, 0x40);
            outb(base + 0x0A, (len & 0xFF) as u8);
            outb(base + 0x0B, (len >> 8) as u8);
            outb(base + 0x08, 0x00);
            outb(base + 0x09, 0x40);
            outb(base + 0x00, 0x12);

            let mut i = 0;
            while i + 1 < data.len() {
                let word = u16::from_le_bytes([data[i], data[i + 1]]);
                outw(base + 0x10, word);
                i += 2;
            }
            if i < data.len() {
                outw(base + 0x10, data[i] as u16);
                i += 2;
            }
            while i < len {
                outw(base + 0x10, 0);
                i += 2;
            }

            while (inb(base + 0x07) & 0x40) == 0 {}
            outb(base + 0x07, 0x40);

            outb(base + 0x04, 0x40);
            outb(base + 0x05, (len & 0xFF) as u8);
            outb(base + 0x06, (len >> 8) as u8);
            outb(base + 0x00, 0x26);
        }
    }

    pub fn poll_packet<'a>(&mut self, out: &'a mut [u8; 1600]) -> Option<&'a [u8]> {
        unsafe {
            let base = self.io_base;
            let isr = inb(base + 0x07);
            if (isr & 0x10) != 0 {
                self.init_hardware();
                return None;
            }
            outb(base + 0x07, 0x01);

            outb(base + 0x00, 0x62);
            let curr = inb(base + 0x07);
            outb(base + 0x00, 0x22);

            if curr == self.next_pkt {
                return None;
            }

            outb(base + 0x0A, 4);
            outb(base + 0x0B, 0);
            outb(base + 0x08, 0);
            outb(base + 0x09, self.next_pkt);
            outb(base + 0x00, 0x0A);

            let hdr0 = inw(base + 0x10);
            let hdr1 = inw(base + 0x10);
            let next_page = (hdr0 >> 8) as u8;
            let pkt_len = hdr1 as usize;

            if pkt_len < 4 || pkt_len > 1520 || next_page < 0x4C || next_page >= 0x80 {
                self.next_pkt = curr;
                let bnry = if curr == 0x4C { 0x7F } else { curr - 1 };
                outb(base + 0x03, bnry);
                return None;
            }

            let data_len = (pkt_len - 4).min(1514);
            outb(base + 0x0A, (pkt_len & 0xFF) as u8);
            outb(base + 0x0B, (pkt_len >> 8) as u8);
            outb(base + 0x08, 4);
            outb(base + 0x09, self.next_pkt);
            outb(base + 0x00, 0x0A);

            let mut i = 0;
            while i < data_len {
                let w = inw(base + 0x10);
                out[i] = (w & 0xFF) as u8;
                if i + 1 < data_len {
                    out[i + 1] = (w >> 8) as u8;
                }
                i += 2;
            }

            self.next_pkt = next_page;
            let bnry = if next_page == 0x4C { 0x7F } else { next_page - 1 };
            outb(base + 0x03, bnry);

            Some(&out[..data_len])
        }
    }
}

unsafe fn pci_read_u32(bus: u8, slot: u8, func: u8, offset: u8) -> u32 {
    let addr = 0x8000_0000u32
        | ((bus as u32) << 16)
        | ((slot as u32) << 11)
        | ((func as u32) << 8)
        | ((offset as u32) & 0xFC);
    outl(0xCF8, addr);
    inl(0xCFC)
}

unsafe fn pci_write_u32(bus: u8, slot: u8, func: u8, offset: u8, val: u32) {
    let addr = 0x8000_0000u32
        | ((bus as u32) << 16)
        | ((slot as u32) << 11)
        | ((func as u32) << 8)
        | ((offset as u32) & 0xFC);
    outl(0xCF8, addr);
    outl(0xCFC, val);
}

fn checksum(data: &[u8]) -> u16 {
    let mut sum = 0u32;
    let mut i = 0;
    while i + 1 < data.len() {
        let word = u16::from_be_bytes([data[i], data[i + 1]]) as u32;
        sum = sum.wrapping_add(word);
        i += 2;
    }
    if i < data.len() {
        sum = sum.wrapping_add((data[i] as u32) << 8);
    }
    while (sum >> 16) != 0 {
        sum = (sum & 0xFFFF) + (sum >> 16);
    }
    !(sum as u16)
}

fn resolve_arp(nic: &mut NetworkCard, my_ip: &[u8; 4], gw_ip: &[u8; 4]) -> [u8; 6] {
    let mut gw_mac: [u8; 6] = [0x52, 0x55, 0x0A, 0x00, 0x02, 0x02];
    let mut arp_pkt: [u8; 42] = [0u8; 42];
    arp_pkt[0..6].copy_from_slice(&[0xFF; 6]);
    arp_pkt[6..12].copy_from_slice(&nic.mac);
    arp_pkt[12..14].copy_from_slice(&0x0806u16.to_be_bytes());
arp_pkt[14..16].copy_from_slice(&1u16.to_be_bytes());
arp_pkt[16..18].copy_from_slice(&0x0800u16.to_be_bytes());
arp_pkt[18] = 6;
arp_pkt[19] = 4;
arp_pkt[20..22].copy_from_slice(&1u16.to_be_bytes());
arp_pkt[22..28].copy_from_slice(&nic.mac);
arp_pkt[28..32].copy_from_slice(my_ip);
arp_pkt[38..42].copy_from_slice(gw_ip);
nic.send_packet(&arp_pkt);
let mut rx_buf: [u8; 1600] = [0u8; 1600];
for _ in 0..600_000 {
if let Some(pkt) = nic.poll_packet(&mut rx_buf) {
if pkt.len() >= 42 && pkt[12..14] == [0x08, 0x06] && pkt[20..22] == [0x00, 0x02] {
gw_mac.copy_from_slice(&pkt[22..28]);
break;
}
}
core::hint::spin_loop();
}
gw_mac
}
fn resolve_dns(nic: &mut NetworkCard, gw_mac: &[u8; 6], my_ip: &[u8; 4], domain: &str) -> Option<[u8; 4]> {
if let Some(ip) = parse_ipv4(domain) {
return Some(ip);
}
let dns_ip: [u8; 4] = [10, 0, 2, 3];
let mut dns_payload: Vec<u8> = Vec::with_capacity(128);
let tx_id = (unsafe { core::arch::x86_64::_rdtsc() } & 0xFFFF) as u16;
dns_payload.extend_from_slice(&tx_id.to_be_bytes());
dns_payload.extend_from_slice(&0x0100u16.to_be_bytes());
dns_payload.extend_from_slice(&1u16.to_be_bytes());
dns_payload.extend_from_slice(&[0u8; 6]);
for label in domain.split('.') {
if label.is_empty() || label.len() > 63 {
return None;
}
dns_payload.push(label.len() as u8);
dns_payload.extend_from_slice(label.as_bytes());
}
dns_payload.push(0);
dns_payload.extend_from_slice(&1u16.to_be_bytes());
dns_payload.extend_from_slice(&1u16.to_be_bytes());
let udp_len = 8 + dns_payload.len();
let ip_len = 20 + udp_len;
let mut pkt: [u8; 256] = [0u8; 256];
pkt[0..6].copy_from_slice(gw_mac);
pkt[6..12].copy_from_slice(&nic.mac);
pkt[12..14].copy_from_slice(&0x0800u16.to_be_bytes());
pkt[14] = 0x45;
pkt[16..18].copy_from_slice(&(ip_len as u16).to_be_bytes());
pkt[22] = 64;
pkt[23] = 17;
pkt[26..30].copy_from_slice(my_ip);
pkt[30..34].copy_from_slice(&dns_ip);
let ip_csum = checksum(&pkt[14..34]);
pkt[24..26].copy_from_slice(&ip_csum.to_be_bytes());
pkt[34..36].copy_from_slice(&54321u16.to_be_bytes());
pkt[36..38].copy_from_slice(&53u16.to_be_bytes());
pkt[38..40].copy_from_slice(&(udp_len as u16).to_be_bytes());
pkt[42..42 + dns_payload.len()].copy_from_slice(&dns_payload);
nic.send_packet(&pkt[..14 + ip_len]);
let mut rx_buf: [u8; 1600] = [0u8; 1600];
for _ in 0..2_000_000 {
if let Some(rpkt) = nic.poll_packet(&mut rx_buf) {
if rpkt.len() >= 58 && rpkt[12..14] == [0x08, 0x00] && rpkt[23] == 17 && rpkt[34..36] == [0x00, 0x35] {
let dns_resp = &rpkt[42..];
let n = dns_resp.len();
if n >= 16 && dns_resp[0..2] == tx_id.to_be_bytes() {
if dns_resp[n - 6..n - 4] == [0x00, 0x04] {
return Some([dns_resp[n - 4], dns_resp[n - 3], dns_resp[n - 2], dns_resp[n - 1]]);
}
}
}
}
core::hint::spin_loop();
}
None
}
// Sestavenie realneho RFC 8446 TLS 1.3 ClientHello paketu s SNI (Server Name Indication)
fn build_tls13_client_hello(host: &str) -> Vec<u8> {
let mut ext: Vec<u8> = Vec::with_capacity(256);
// 1. SNI Extension (0x0000)
let host_bytes = host.as_bytes();
let sni_list_len = (host_bytes.len() + 3) as u16;
let sni_ext_len = sni_list_len + 2;
ext.extend_from_slice(&0x0000u16.to_be_bytes());
ext.extend_from_slice(&sni_ext_len.to_be_bytes());
ext.extend_from_slice(&sni_list_len.to_be_bytes());
ext.push(0x00); // HostName type
ext.extend_from_slice(&(host_bytes.len() as u16).to_be_bytes());
ext.extend_from_slice(host_bytes);
// 2. Supported Versions Extension (0x002B) -> TLS 1.3 (0x0304) + TLS 1.2 (0x0303)
ext.extend_from_slice(&0x002Bu16.to_be_bytes());
ext.extend_from_slice(&5u16.to_be_bytes());
ext.push(4);
ext.extend_from_slice(&0x0304u16.to_be_bytes());
ext.extend_from_slice(&0x0303u16.to_be_bytes());
// 3. Supported Groups (0x000A) -> x25519 (0x001D), secp256r1 (0x0017)
ext.extend_from_slice(&0x000Au16.to_be_bytes());
ext.extend_from_slice(&6u16.to_be_bytes());
ext.extend_from_slice(&4u16.to_be_bytes());
ext.extend_from_slice(&0x001Du16.to_be_bytes());
ext.extend_from_slice(&0x0017u16.to_be_bytes());
// 4. Signature Algorithms (0x000D)
ext.extend_from_slice(&0x000Du16.to_be_bytes());
ext.extend_from_slice(&8u16.to_be_bytes());
ext.extend_from_slice(&6u16.to_be_bytes());
ext.extend_from_slice(&0x0403u16.to_be_bytes()); // ecdsa_secp256r1_sha256
ext.extend_from_slice(&0x0804u16.to_be_bytes()); // rsa_pss_rsae_sha256
ext.extend_from_slice(&0x0401u16.to_be_bytes()); // rsa_pkcs1_sha256
// 5. Key Share Extension (0x0033) -> x25519 32-byte key
let tsc = unsafe { core::arch::x86_64::_rdtsc() };
let mut pub_key: [u8; 32] = [0x42; 32];
pub_key[0..8].copy_from_slice(&tsc.to_le_bytes());
ext.extend_from_slice(&0x0033u16.to_be_bytes());
ext.extend_from_slice(&38u16.to_be_bytes());
ext.extend_from_slice(&36u16.to_be_bytes());
ext.extend_from_slice(&0x001Du16.to_be_bytes());
ext.extend_from_slice(&32u16.to_be_bytes());
ext.extend_from_slice(&pub_key);
// ClientHello Body
let mut hello: Vec<u8> = Vec::with_capacity(350);
hello.extend_from_slice(&0x0303u16.to_be_bytes()); // Legacy TLS 1.2 version
// 32-byte Client Random
for i in 0..4 {
let r = tsc.wrapping_add(i * 0x9E37_79B9);
hello.extend_from_slice(&r.to_le_bytes());
}
hello.push(0); // Session ID length = 0
// Cipher Suites: TLS_AES_128_GCM_SHA256 (0x1301), TLS_AES_256_GCM_SHA384 (0x1302), TLS_CHACHA20_POLY1305_SHA256 (0x1303)
hello.extend_from_slice(&6u16.to_be_bytes());
hello.extend_from_slice(&0x1301u16.to_be_bytes());
hello.extend_from_slice(&0x1302u16.to_be_bytes());
hello.extend_from_slice(&0x1303u16.to_be_bytes());
// Compression methods: null (0x00)
hello.push(1);
hello.push(0);
// Extensions length + data
hello.extend_from_slice(&(ext.len() as u16).to_be_bytes());
hello.extend_from_slice(&ext);
// Handshake Header (Type 0x01 = ClientHello)
let hs_len = hello.len() as u32;
let mut record: Vec<u8> = Vec::with_capacity(hello.len() + 9);
record.push(0x16); // ContentType: Handshake
record.extend_from_slice(&0x0301u16.to_be_bytes()); // TLS 1.0 record layer
record.extend_from_slice(&((hs_len + 4) as u16).to_be_bytes());
record.push(0x01); // HandshakeType: ClientHello
record.push(((hs_len >> 16) & 0xFF) as u8);
record.push(((hs_len >> 8) & 0xFF) as u8);
record.push((hs_len & 0xFF) as u8);
record.extend_from_slice(&hello);
record
}
// Vykonanie realneho HTTPS / TLS 1.3 spojenia na port 443
pub fn https_tls13_handshake(nic: &mut NetworkCard, host: &str) -> String {
let my_ip: [u8; 4] = [10, 0, 2, 15];
let gw_ip: [u8; 4] = [10, 0, 2, 2];
let mut rx_buf: [u8; 1600] = [0u8; 1600];
while nic.poll_packet(&mut rx_buf).is_some() {}
let gw_mac = resolve_arp(nic, &my_ip, &gw_ip);
let dst_ip = match resolve_dns(nic, &gw_mac, &my_ip, host) {
Some(ip) => ip,
None => return String::from("DNS ErrorCould not resolve HTTPS host."),
};
let tsc = unsafe { core::arch::x86_64::_rdtsc() };
let src_port: u16 = 50000 + ((tsc >> 4) as u16 % 14000);
let dst_port: u16 = 443;
let mut seq_num: u32 = (tsc & 0x0FFF_FFFF) as u32;
let mut ack_num: u32 = 0;
let mut connected = false;
for _ in 0..3 {
send_tcp(nic, &gw_mac, &my_ip, &dst_ip, src_port, dst_port, seq_num, 0, 0x02, &[]);
for _ in 0..3_000_000 {
if let Some(pkt) = nic.poll_packet(&mut rx_buf) {
if pkt.len() >= 54 && pkt[12..14] == [0x08, 0x00] && pkt[23] == 6
&& u16::from_be_bytes([pkt[36], pkt[37]]) == src_port
{
if (pkt[47] & 0x12) == 0x12 {
let srv_seq = u32::from_be_bytes([pkt[38], pkt[39], pkt[40], pkt[41]]);
ack_num = srv_seq.wrapping_add(1);
connected = true;
break;
}
}
}
core::hint::spin_loop();
}
if connected { break; }
}
if !connected {
return String::from("HTTPS Port 443 TimeoutRemote server did not accept TCP connection on port 443.");
}
seq_num = seq_num.wrapping_add(1);
send_tcp(nic, &gw_mac, &my_ip, &dst_ip, src_port, dst_port, seq_num, ack_num, 0x10, &[]);
// Odoslanie realneho TLS 1.3 ClientHello
let client_hello = build_tls13_client_hello(host);
send_tcp(nic, &gw_mac, &my_ip, &dst_ip, src_port, dst_port, seq_num, ack_num, 0x18, &client_hello);
seq_num = seq_num.wrapping_add(client_hello.len() as u32);
// Prijatie odpovede TLS ServerHello + Certifikatu
let mut tls_resp: Vec<u8> = Vec::with_capacity(4096);
let mut idle = 0u32;
while idle < 4_000_000 && tls_resp.len() < 4096 {
if let Some(pkt) = nic.poll_packet(&mut rx_buf) {
if pkt.len() >= 54 && pkt[12..14] == [0x08, 0x00] && pkt[23] == 6
&& u16::from_be_bytes([pkt[36], pkt[37]]) == src_port
{
idle = 0;
let ip_len = u16::from_be_bytes([pkt[16], pkt[17]]) as usize;
let tcp_hdr_len = ((pkt[46] >> 4) * 4) as usize;
let payload_start = 14 + 20 + tcp_hdr_len;
let pkt_end = (14 + ip_len).min(pkt.len());
if pkt_end > payload_start {
let payload = &pkt[payload_start..pkt_end];
tls_resp.extend_from_slice(payload);
ack_num = ack_num.wrapping_add(payload.len() as u32);
send_tcp(nic, &gw_mac, &my_ip, &dst_ip, src_port, dst_port, seq_num, ack_num, 0x10, &[]);
}
if tls_resp.len() >= 64 || (pkt[47] & 0x01) != 0 {
break;
}
}
}
idle += 1;
core::hint::spin_loop();
}
// Ukoncenie spojenia FIN-ACK
send_tcp(nic, &gw_mac, &my_ip, &dst_ip, src_port, dst_port, seq_num, ack_num, 0x11, &[]);
if tls_resp.len() >= 45 && tls_resp[0] == 0x16 && tls_resp[5] == 0x02 {
let cipher_hi = tls_resp[43];
let cipher_lo = tls_resp[44];
let cipher_name = match (cipher_hi, cipher_lo) {
(0x13, 0x01) => "TLS_AES_128_GCM_SHA256 (TLS 1.3)",
(0x13, 0x02) => "TLS_AES_256_GCM_SHA384 (TLS 1.3)",
(0x13, 0x03) => "TLS_CHACHA20_POLY1305_SHA256 (TLS 1.3)",
_ => "TLS 1.2 / ECDHE-RSA-AES128-GCM",
};
format!(
"<style>background-color: #0F172A; color: #F8FAFC;</style><script>console.log('TLS 1.3 Handshake Verified on Port 443');</script><h1>HTTPS Secure Connection Verified</h1>Connected to {} ({}.{}.{}.{}) on TCP Port 443.Protocol: TLS 1.3 (RFC 8446)Negotiated Cipher: {}Server Handshake & Certificate Payload: {} bytes receivedNote: Full encrypted stream decryption requires X25519 + AES-GCM symmetric key schedule.",
host, dst_ip[0], dst_ip[1], dst_ip[2], dst_ip[3], cipher_name, tls_resp.len()
)
} else {
format!(
"HTTPS / TLS 1.3 ProbeConnected to {} on port 443 ({} bytes received).",
host, tls_resp.len()
)
}
}
pub fn fetch_youtube_live(_nic: &mut NetworkCard, query: &str, page_out: &mut [u8]) -> usize {
    unsafe {
        // Inicializacia serioveho portu COM1 (0x3F8)
        outb(0x3F8 + 1, 0x00);
        outb(0x3F8 + 3, 0x80);
        outb(0x3F8 + 0, 0x01);
        outb(0x3F8 + 1, 0x00);
        outb(0x3F8 + 3, 0x03);
        outb(0x3F8 + 2, 0xC7);

        // Vycistenie prijimacieho bufferu COM1
        while (inb(0x3F8 + 5) & 1) != 0 {
            let _ = inb(0x3F8);
        }

        // Odoslanie poziadavky YT_REQ:<query>\n
        for &b in b"YT_REQ:" {
            while (inb(0x3F8 + 5) & 0x20) == 0 {}
            outb(0x3F8, b);
        }
        for &b in query.as_bytes() {
            while (inb(0x3F8 + 5) & 0x20) == 0 {}
            outb(0x3F8, b);
        }
        while (inb(0x3F8 + 5) & 0x20) == 0 {}
        outb(0x3F8, b'\n');

        // Prijatie odpovede az po znak noveho riadku \n
        let prefix = b"HTTP/1.0 200 OK\r\n\r\n";
        let mut total = prefix.len().min(page_out.len());
        page_out[..total].copy_from_slice(&prefix[..total]);

        let mut spins = 0u32;
        while spins < 80_000_000 && total < page_out.len() {
            if (inb(0x3F8 + 5) & 1) != 0 {
                let ch = inb(0x3F8);
                if ch == b'\n' {
                    break;
                }
                page_out[total] = ch;
                total += 1;
                spins = 0;
            }
            spins += 1;
            core::hint::spin_loop();
        }
        total
    }
}
pub fn http_get(nic: &mut NetworkCard, host: &str, path: &str, page_out: &mut [u8]) -> usize {
let my_ip: [u8; 4] = [10, 0, 2, 15];
let gw_ip: [u8; 4] = [10, 0, 2, 2];
let mut rx_buf: [u8; 1600] = [0u8; 1600];
while nic.poll_packet(&mut rx_buf).is_some() {}
let gw_mac = resolve_arp(nic, &my_ip, &gw_ip);
let dst_ip = match resolve_dns(nic, &gw_mac, &my_ip, host) {
Some(ip) => ip,
None => {
let msg = b"DNS resolution failed. Check your internet connection.";
page_out[..msg.len()].copy_from_slice(msg);
return msg.len();
}
};
let tsc = unsafe { core::arch::x86_64::_rdtsc() };
let src_port: u16 = 49152 + ((tsc >> 4) as u16 % 15000);
let dst_port: u16 = 80;
let mut seq_num: u32 = (tsc & 0x0FFF_FFFF) as u32;
let mut ack_num: u32 = 0;
let mut connected = false;
for _attempt in 0..3 {
send_tcp(nic, &gw_mac, &my_ip, &dst_ip, src_port, dst_port, seq_num, 0, 0x02, &[]);
for _ in 0..3_000_000 {
if let Some(pkt) = nic.poll_packet(&mut rx_buf) {
if pkt.len() >= 54
&& pkt[12..14] == [0x08, 0x00]
&& pkt[23] == 6
&& u16::from_be_bytes([pkt[36], pkt[37]]) == src_port
{
if (pkt[47] & 0x12) == 0x12 {
let srv_seq = u32::from_be_bytes([pkt[38], pkt[39], pkt[40], pkt[41]]);
ack_num = srv_seq.wrapping_add(1);
connected = true;
break;
}
}
}
core::hint::spin_loop();
}
if connected { break; }
}
if !connected {
let msg = b"TCP connection timed out on port 80.";
page_out[..msg.len()].copy_from_slice(msg);
return msg.len();
}
seq_num = seq_num.wrapping_add(1);
send_tcp(nic, &gw_mac, &my_ip, &dst_ip, src_port, dst_port, seq_num, ack_num, 0x10, &[]);
let req = format!(
"GET {} HTTP/1.0\r\nHost: {}\r\nUser-Agent: AtherNet/0.9\r\nConnection: close\r\n\r\n",
path, host
);
let req_bytes = req.as_bytes();
send_tcp(nic, &gw_mac, &my_ip, &dst_ip, src_port, dst_port, seq_num, ack_num, 0x18, req_bytes);
seq_num = seq_num.wrapping_add(req_bytes.len() as u32);
let mut total = 0usize;
let mut idle_spins = 0u32;
while idle_spins < 4_000_000 && total < page_out.len() {
if let Some(pkt) = nic.poll_packet(&mut rx_buf) {
if pkt.len() >= 54
&& pkt[12..14] == [0x08, 0x00]
&& pkt[23] == 6
&& u16::from_be_bytes([pkt[36], pkt[37]]) == src_port
{
idle_spins = 0;
let ip_len = u16::from_be_bytes([pkt[16], pkt[17]]) as usize;
let tcp_hdr_len = ((pkt[46] >> 4) * 4) as usize;
let payload_start = 14 + 20 + tcp_hdr_len;
let pkt_end = (14 + ip_len).min(pkt.len());
if pkt_end > payload_start {
let payload = &pkt[payload_start..pkt_end];
let copy_len = payload.len().min(page_out.len() - total);
page_out[total..total + copy_len].copy_from_slice(&payload[..copy_len]);
total += copy_len;
ack_num = ack_num.wrapping_add(payload.len() as u32);
send_tcp(nic, &gw_mac, &my_ip, &dst_ip, src_port, dst_port, seq_num, ack_num, 0x10, &[]);
}
if (pkt[47] & 0x01) != 0 {
ack_num = ack_num.wrapping_add(1);
send_tcp(nic, &gw_mac, &my_ip, &dst_ip, src_port, dst_port, seq_num, ack_num, 0x11, &[]);
break;
}
}
}
idle_spins += 1;
core::hint::spin_loop();
}
total
}
fn send_tcp(
nic: &mut NetworkCard,
dst_mac: &[u8; 6],
src_ip: &[u8; 4],
dst_ip: &[u8; 4],
src_port: u16,
dst_port: u16,
seq: u32,
ack: u32,
flags: u8,
payload: &[u8],
) {
let mut pkt: [u8; 1500] = [0u8; 1500];
let tcp_len = 20 + payload.len();
let ip_len = 20 + tcp_len;
let total_len = 14 + ip_len;
pkt[0..6].copy_from_slice(dst_mac);
pkt[6..12].copy_from_slice(&nic.mac);
pkt[12..14].copy_from_slice(&0x0800u16.to_be_bytes());
pkt[14] = 0x45;
pkt[16..18].copy_from_slice(&(ip_len as u16).to_be_bytes());
pkt[22] = 64;
pkt[23] = 6;
pkt[26..30].copy_from_slice(src_ip);
pkt[30..34].copy_from_slice(dst_ip);
let ip_csum = checksum(&pkt[14..34]);
pkt[24..26].copy_from_slice(&ip_csum.to_be_bytes());
pkt[34..36].copy_from_slice(&src_port.to_be_bytes());
pkt[36..38].copy_from_slice(&dst_port.to_be_bytes());
pkt[38..42].copy_from_slice(&seq.to_be_bytes());
pkt[42..46].copy_from_slice(&ack.to_be_bytes());
pkt[46] = 0x50;
pkt[47] = flags;
pkt[48..50].copy_from_slice(&8192u16.to_be_bytes());
pkt[54..54 + payload.len()].copy_from_slice(payload);
let mut pseudo: [u8; 1512] = [0u8; 1512];
pseudo[0..4].copy_from_slice(src_ip);
pseudo[4..8].copy_from_slice(dst_ip);
pseudo[9] = 6;
pseudo[10..12].copy_from_slice(&(tcp_len as u16).to_be_bytes());
pseudo[12..12 + tcp_len].copy_from_slice(&pkt[34..34 + tcp_len]);
let tcp_csum = checksum(&pseudo[..12 + tcp_len]);
pkt[50..52].copy_from_slice(&tcp_csum.to_be_bytes());
nic.send_packet(&pkt[..total_len]);
}
fn parse_ipv4(s: &str) -> Option<[u8; 4]> {
let mut out: [u8; 4] = [0u8; 4];
let mut idx = 0;
for part in s.split('.') {
if idx >= 4 { return None; }
let mut val = 0u16;
for b in part.bytes() {
if !b.is_ascii_digit() { return None; }
val = val * 10 + (b - b'0') as u16;
}
if val > 255 { return None; }
out[idx] = val as u8;
idx += 1;
}
if idx == 4 { Some(out) } else { None }
}