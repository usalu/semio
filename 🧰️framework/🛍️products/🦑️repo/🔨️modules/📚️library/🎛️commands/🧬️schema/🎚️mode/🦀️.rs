//! 🎚️ The compiler intent of the schema producers: prototype or release, carried through the environment of every child exactly as the TypeScript `schemaCompilerEnvironmentV1` does.
//! @see 🟦️.ts (the TypeScript twin)
//! @see ../../../../../../../🔨️modules/🏃️process/🏗️build/🎚️mode/🧬️schema/🔣️.json (the admitted build modes)

use crate::Text;
use std::collections::BTreeMap;

/// 🔑️ The environment variable that carries the build mode.
pub const VARIABLE: &str = "SEMIO_BUILD_MODE";

/// 🎛️ Reads one build intent without accepting aliases.
pub fn read_build_mode(value: &str) -> Result<&'static str, Text> {
    match value {
        "prototype" => Ok("prototype"),
        "release" => Ok("release"),
        _ => Err(Text { en: "Build mode must be prototype or release".to_owned(), de: "Der Build-Modus muss prototype oder release sein".to_owned() }),
    }
}

/// 🌱️ Selects the mode: an explicit choice, else the environment, else prototype.
pub fn compiler_mode(environment: &dyn Fn(&str) -> Option<String>, selected: Option<&str>) -> Result<&'static str, Text> {
    match selected.map(str::to_owned).or_else(|| environment(VARIABLE)) {
        Some(value) => read_build_mode(&value),
        None => Ok("prototype"),
    }
}

/// 🧬️ The child environment: the given values with the admitted mode set.
pub fn compiler_environment(values: &BTreeMap<String, String>, selected: Option<&str>) -> Result<BTreeMap<String, String>, Text> {
    let mode = compiler_mode(&|name| values.get(name).cloned(), selected)?;
    let mut environment = values.clone();
    environment.insert(VARIABLE.to_owned(), mode.to_owned());
    Ok(environment)
}
