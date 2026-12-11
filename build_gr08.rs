// gr08 fork (branch gr08-lib): copies `pub enum Action` (with the attributes
// right above it) out of src/main.rs into OUT_DIR, so the library in
// src/lib.rs has the very same enum the binary has. Nothing upstream is
// edited besides the two lines in build.rs that include and call this.
fn gr08_extract_action() {
    println!("cargo:rerun-if-changed=src/main.rs");
    let src = std::fs::read_to_string("src/main.rs").expect("gr08: read src/main.rs");
    let lines: Vec<&str> = src.lines().collect();
    let start = lines
        .iter()
        .position(|l| l.starts_with("pub enum Action {"))
        .expect("gr08: `pub enum Action {` not found in src/main.rs");
    let mut first = start;
    while first > 0 && lines[first - 1].trim_start().starts_with("#[") {
        first -= 1;
    }
    let end = start
        + lines[start..]
            .iter()
            .position(|l| *l == "}")
            .expect("gr08: end of `enum Action` not found");
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("gr08_action.rs");
    std::fs::write(out, lines[first..=end].join("\n") + "\n").expect("gr08: write gr08_action.rs");
}
