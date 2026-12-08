// The size of the host stack the game runs on, in bytes. Not a module: `loader.rs` includes this
// expression for the game's thread, and the generated `build.rs` for macOS's main thread.
512 * 1024 * 1024
