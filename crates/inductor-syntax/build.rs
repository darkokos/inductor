use std::process::exit;

fn main() {
    println!("cargo:rerun-if-changed=grammar/inductor.rustemo");

    if let Err(e) = rustemo_compiler::Settings::new().process_dir() {
        eprintln!("{e}");
        exit(1);
    }
}
