use std::{env, fs};
use sysinfo::System;

fn main() {
    let mut sys = System::new_all();
    sys.refresh_all();

    let used_gb = sys.used_memory() as f64 / 1_073_741_824.0;
    let total_gb = sys.total_memory() as f64 / 1_073_741_824.0;
    // convert the memory in bytes to Giga bytes

    let info = os_info::get();

    let os_release = fs::read_to_string("/etc/os-release").unwrap();

    let distro = os_release
        .lines()
        .find(|line| line.starts_with("ID="))
        .unwrap_or("")
        .trim_start_matches("ID=");

    let ascii = match distro {
        "cachyos" => include_str!("ascii/cachyos.txt"),
        "arch" => include_str!("ascii/arch.txt"),
        "debian" => include_str!("ascii/debian.txt"),
        "fedora" => include_str!("ascii/fedora.txt"),
        "ubuntu" => include_str!("ascii/ubuntu.txt"),
        "nixos" => include_str!("ascii/nixos.txt"),
        _ => include_str!("ascii/default.txt"),
    };

    println!("{}", ascii);

    println!("OS: {}", info.os_type());
    match System::kernel_version() {
        Some(version) => println!("Kernel: {}", version),
        None => println!("Could not get kernel version"),
    }
    println!("Host: {}", System::host_name().unwrap_or_default());
    println!("CPU: {}", sys.cpus()[0].brand());
    println!("Cores: {}", sys.cpus().len());
    println!("Memory: {:.1}GB / {:.1}GB", used_gb, total_gb);
    match env::var("SHELL") {
        Ok(shell) => println!("Shell: {}", shell),
        Err(_) => println!("SHELL not set"),
    }
}
