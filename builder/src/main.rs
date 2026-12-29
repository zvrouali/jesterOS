use std::path::PathBuf;

fn main() {
    let kernel = PathBuf::from(
        std::env::args().nth(1).expect("usage: builder <kernel-elf>"),
    );
    let dir = kernel.parent().unwrap();
    let bios = dir.join("os-bios.img");
    bootloader::BiosBoot::new(&kernel)
        .create_disk_image(&bios)
        .unwrap();
    println!("created {}", bios.display());
}
