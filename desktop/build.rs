fn main() {
    // From tauri-build 2.8, Tauri's Windows app manifest (with Common
    // Controls v6) is linked into every target, the test binaries too, which
    // a test linking Tauri needs to start at all.
    tauri_build::build();
}
