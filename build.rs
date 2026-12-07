use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=icon.rc");
    println!("cargo:rerun-if-changed=icon.ico");
    match std::env::var("CARGO_CFG_TARGET_OS").unwrap().as_str() {
        // SDL's Cocoa window must run on the initial thread, which needs the
        // same stack space as the game thread on Windows and Linux.
        "macos" => {
            println!("cargo:rustc-link-arg=-Wl,-stack_size,0x20000000");
            return;
        }
        "windows" => {}
        _ => return,
    }
    let object = format!("{}/icon.o", std::env::var("OUT_DIR").unwrap());
    let status = Command::new("x86_64-w64-mingw32-windres")
        .args(["icon.rc", "-O", "coff", "-o", &object])
        .status()
        .expect("windres isn't available");
    assert!(status.success(), "windres failed");
    println!("cargo:rustc-link-arg={object}");
}
