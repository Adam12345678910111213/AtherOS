use std::path::PathBuf;

fn main() {
    let kernel_path = PathBuf::from("../kernel/target/x86_64-unknown-none/release/ather_kernel");
    let bios_path = PathBuf::from("../atheros-bios.img");

    bootloader::BiosBoot::new(&kernel_path)
        .create_disk_image(&bios_path)
        .expect("Failed to create AtherOS disk image");
}