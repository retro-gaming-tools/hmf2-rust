use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=icon.rc");
    println!("cargo:rerun-if-changed=icon.ico");
    println!("cargo:rerun-if-changed=runtime/src/host_stack.rs");
    let target = std::env::var("CARGO_CFG_TARGET_OS").unwrap();
    if target == "macos" {
        // SDL's Cocoa window has to be on the main thread, so the game runs there.
        let stack: usize = include!("runtime/src/host_stack.rs");
        println!("cargo:rustc-link-arg=-Wl,-stack_size,{stack:#x}");
    }
    if target != "windows" {
        return;
    }
    let object = format!("{}/icon.o", std::env::var("OUT_DIR").unwrap());
    let status = Command::new("x86_64-w64-mingw32-windres")
        .args(["icon.rc", "-O", "coff", "-o", &object])
        .status()
        .expect("windres isn't available");
    assert!(status.success(), "windres failed");
    println!("cargo:rustc-link-arg={object}");
}
