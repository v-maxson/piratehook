use std::path::PathBuf;

fn main() {
        let crate_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

        let out = crate_dir
                .join("..")
                .join("..")
                .join("dist")
                .join("piratehook.h");

        if let Some(parent) = out.parent() {
                let _ = std::fs::create_dir_all(parent);
        }

        println!("cargo:rerun-if-changed=src/ffi.rs");
        println!("cargo:rerun-if-changed=cbindgen.toml");

        match cbindgen::generate(&crate_dir) {
                Ok(bindings) => {
                        bindings.write_to_file(&out);
                }
                Err(e) => println!("cargo:warning=cbindgen failed: {e}"),
        }
}
