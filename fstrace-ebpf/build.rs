use which::which;

// bpf-linker is a CLI tool that turns the compiled BPF object into a loadable ELF file.
// Explicitly check that it's installed.
fn main() {
    let bpf_linker =
        which("bpf-linker").expect("bpf-linker not found. Install with `cargo install bpf-linker`");

    println!("cargo:rerun-if-changed={}", bpf_linker.to_str().unwrap());
}
