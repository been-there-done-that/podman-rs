use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = root();
    let schema_path = root.join("spec").join("podman-definitions.schema.json");
    let output_path = root
        .join("crates")
        .join("podman-rs")
        .join("src")
        .join("models")
        .join("generated.rs");

    let schema_text = fs::read_to_string(&schema_path)?;
    let schema: schemars::schema::RootSchema = serde_json::from_str(&schema_text)?;

    let settings = typify::TypeSpaceSettings::default();
    let mut types = typify::TypeSpace::new(&settings);
    types.add_root_schema(schema)?;

    let header = "// Generated from the Podman API definitions. Do not edit by hand.\n\
                  // Regenerate with `cargo xtask`.\n\n";

    let mut child = Command::new("rustfmt")
        .args(["--edition", "2024", "--emit", "stdout"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(format!("{header}{}", types.to_stream()?).as_bytes())?;
    let formatted = child.wait_with_output()?;
    if !formatted.status.success() {
        return Err("rustfmt failed while generating models".into());
    }
    fs::write(&output_path, &formatted.stdout)?;
    println!("wrote {}", output_path.display());
    Ok(())
}
