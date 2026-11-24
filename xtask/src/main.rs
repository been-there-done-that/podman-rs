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
                  // Regenerate with `cargo xtask`.\n\n\
                  fn null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>\n\
                  where\n\
                      D: serde::Deserializer<'de>,\n\
                      T: serde::de::DeserializeOwned + Default,\n\
                  {\n\
                      <Option<T> as serde::Deserialize>::deserialize(deserializer)\n\
                          .map(Option::unwrap_or_default)\n\
                  }\n\n";

    let first = rustfmt(&format!("{header}{}", types.to_stream()?))?;
    let second = rustfmt(&patch_nullable_fields(&drop_debug_derive(&first)))?;
    fs::write(&output_path, second)?;
    println!("wrote {}", output_path.display());
    Ok(())
}

/// Types whose generated `Debug` would print secrets. The derive is removed
/// here and a redacting impl is written by hand in `models/extra.rs`.
const NO_DEBUG_DERIVE: &[&str] = &["AuthConfig"];

/// Removes `Debug` from the derive list of each type in [`NO_DEBUG_DERIVE`].
fn drop_debug_derive(source: &str) -> String {
    let mut lines: Vec<String> = source.lines().map(str::to_owned).collect();
    for name in NO_DEBUG_DERIVE {
        let marker = format!("pub struct {name} {{");
        let index = lines
            .iter()
            .position(|line| line.trim() == marker)
            .unwrap_or_else(|| panic!("generated type {name} not found"));
        let derive = (0..index)
            .rev()
            .find(|&line| lines[line].trim_start().starts_with("#[derive("))
            .unwrap_or_else(|| panic!("no derive attribute above {name}"));
        assert!(
            lines[derive].contains(" Debug,"),
            "derive of {name} has no Debug to remove"
        );
        lines[derive] = lines[derive].replacen(" Debug,", "", 1);
    }
    let mut result = lines.join("\n");
    result.push('\n');
    result
}

fn rustfmt(source: &str) -> Result<String, Box<dyn std::error::Error>> {
    let mut child = Command::new("rustfmt")
        .args(["--edition", "2024", "--emit", "stdout"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    child.stdin.take().unwrap().write_all(source.as_bytes())?;
    let formatted = child.wait_with_output()?;
    if !formatted.status.success() {
        return Err("rustfmt failed while generating models".into());
    }
    Ok(String::from_utf8(formatted.stdout)?)
}

/// Podman often sends `null` for map and list fields that the specification
/// describes as empty collections. Accept both forms for those fields.
fn patch_nullable_fields(source: &str) -> String {
    let mut lines: Vec<String> = source.lines().map(str::to_owned).collect();
    let targets: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| {
            let line = line.trim();
            line.starts_with("pub ")
                && (line.contains(": ::std::vec::Vec<")
                    || line.contains(": ::std::collections::HashMap<")
                    || line.contains(": ::serde_json::Map<"))
        })
        .map(|(index, _)| index)
        .collect();

    for index in targets.into_iter().rev() {
        let mut attribute = None;
        let mut cursor = index;
        while cursor > 0 {
            cursor -= 1;
            let previous = lines[cursor].trim();
            if previous.starts_with("pub ") || previous.starts_with("#[derive") {
                break;
            }
            if previous.starts_with("#[serde(") {
                attribute = Some(cursor);
                break;
            }
        }
        let Some(start) = attribute else {
            continue;
        };
        if lines[start].trim_end().ends_with(")]") {
            if !lines[start].contains("deserialize_with") {
                lines[start] = lines[start].replacen(
                    "#[serde(",
                    "#[serde(deserialize_with = \"null_default\", ",
                    1,
                );
            }
            continue;
        }
        let has_default = (start..index).any(|line| lines[line].trim() == "default,");
        if !has_default || !(start..index).any(|line| lines[line].contains("deserialize_with")) {
            let mut position = index;
            for line in (start..index).rev() {
                if lines[line].trim() == "default," {
                    position = line + 1;
                    break;
                }
            }
            let reference = if has_default { position - 1 } else { start + 1 };
            let indent: String = lines[reference]
                .chars()
                .take_while(|character| character.is_whitespace())
                .collect();
            let mut inserted = String::new();
            if !has_default {
                inserted.push_str(&format!("{indent}default,\n"));
            }
            inserted.push_str(&format!("{indent}deserialize_with = \"null_default\",\n"));
            lines.insert(position, inserted.trim_end_matches('\n').to_owned());
        }
    }
    let mut result = lines.join("\n");
    result.push('\n');
    result
}
