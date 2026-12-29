//! Builds the demos into one self-contained page: `docs/index.html`.
//! Run `cargo run -p bundler` in the `demos` directory.

use base64::prelude::{Engine, BASE64_STANDARD};
use std::{error::Error, fs, path::Path, process::Command};
use wasm_bindgen_cli_support::Bindgen;

const TARGET: &str = "wasm32-unknown-unknown";
const NAME: &str = "dankgine_demos";

fn main() -> Result<(), Box<dyn Error>> {
    let demos = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");

    let status = Command::new(env!("CARGO"))
        .args(["build", "--release", "--target", TARGET])
        .args(["--package", "dankgine-demos"])
        .current_dir(&demos)
        .status()?;
    if !status.success() {
        return Err("could not compile the demos to WebAssembly".into());
    }

    let bindings = demos.join("target/wasm-bindgen");
    Bindgen::new()
        .input_path(demos.join(format!("target/{TARGET}/release/{NAME}.wasm")))
        .no_modules(true)?
        .typescript(false)
        .generate(&bindings)?;

    let wasm = fs::read(bindings.join(format!("{NAME}_bg.wasm")))?;
    let web = demos.join("web");
    let parts = [
        ("/*{{style}}*/", fs::read_to_string(web.join("style.css"))?),
        (
            "/*{{bindings}}*/",
            fs::read_to_string(bindings.join(format!("{NAME}.js")))?,
        ),
        ("{{wasm}}", BASE64_STANDARD.encode(wasm)),
        ("/*{{main}}*/", fs::read_to_string(web.join("main.js"))?),
    ];

    let mut page = fs::read_to_string(web.join("index.html"))?;
    for (placeholder, content) in parts {
        if !page.contains(placeholder) {
            return Err(format!("index.html has no {placeholder}").into());
        }
        page = page.replacen(placeholder, &content, 1);
    }

    let docs = demos.join("../docs");
    fs::create_dir_all(&docs)?;
    fs::write(docs.join("index.html"), &page)?;
    println!("Wrote docs/index.html ({} KB)", page.len() / 1024);
    Ok(())
}
