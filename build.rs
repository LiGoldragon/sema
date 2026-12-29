//! The Logos Libraries generate the Rust modules committed beside the
//! hand-written source; a stale module fails the build.

use logos_zero::{Actualizing, Assembling, File, Module, Nexus, Potential};

fn main() {
    let root = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("manifest"));
    println!("cargo:rerun-if-changed=logos");
    let mut sources: Vec<_> = std::fs::read_dir(root.join("logos"))
        .expect("Logos directory")
        .map(|entry| entry.expect("Logos entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "logos")
        })
        .collect();
    sources.sort();

    let modules: Vec<_> = sources
        .into_iter()
        .map(|path| {
            let stem = path
                .file_stem()
                .expect("stem")
                .to_string_lossy()
                .into_owned();
            let source = std::fs::read_to_string(&path).expect("Logos source");
            let file = Potential::<File>::from(source)
                .actualize()
                .unwrap_or_else(|error| panic!("logos/{stem}.logos does not read: {error:?}"));
            Module { stem, file }
        })
        .collect();
    let nexus = Nexus {
        modules,
        beside: Vec::new(),
    };
    for assembled in nexus.assemble().unwrap_or_else(|refusal| {
        let stem = &nexus.modules[refusal.module].stem;
        panic!("logos/{stem}.logos does not generate: {:?}", refusal.error)
    }) {
        let stem = assembled.stem;
        let generated_path = root.join("src/generated").join(format!("{stem}.rs"));
        println!("cargo:rerun-if-changed={}", generated_path.display());
        let committed = std::fs::read_to_string(&generated_path).unwrap_or_default();
        assert!(
            assembled.rust == committed,
            "src/generated/{stem}.rs is not what logos/{stem}.logos generates"
        );
    }
}
