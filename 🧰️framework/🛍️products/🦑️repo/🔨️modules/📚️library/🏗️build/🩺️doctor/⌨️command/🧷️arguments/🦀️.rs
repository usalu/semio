//! 🧷️ Reads the closed arguments of `repo doctor`; every unknown or repeated option and every unknown area is refused in both languages.
//! @see ../../⌨️command/🟦️.ts

use crate::{areas, text};

/// 📝️ The closed arguments of `repo doctor`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Arguments { pub json: bool, pub fix: bool, pub dry_run: bool, pub strict: bool, pub facts: bool, pub build_routes: bool, pub grow: bool, pub only: Option<Vec<String>>, pub language: Option<String> }

fn both(key: &str, values: &[(&str, String)]) -> String { format!("{}\n{}", text("en", key, values), text("de", key, values)) }

/// 🧷️ Reads the options of `repo doctor`.
pub fn parse(args: &[String]) -> Result<Arguments, String> {
    let mut seen: Vec<String> = Vec::new();
    let mut result = Arguments::default();
    let mut only: Option<String> = None;
    let mut index = 0;
    while index < args.len() {
        let argument = &args[index];
        let cut = argument.find('=');
        let name = cut.map_or(argument.as_str(), |at| &argument[..at]).to_owned();
        if seen.contains(&name) { return Err(both("errorRepeated", &[("option", name)])); }
        seen.push(name.clone());
        match name.as_str() {
            "--only" | "--language" => {
                let value = match cut { Some(at) => Some(argument[at + 1..].to_owned()), None => { index += 1; args.get(index).cloned() } };
                let Some(value) = value.filter(|value| !value.is_empty() && !value.starts_with("--")) else { return Err(both("errorValue", &[("option", name)])); };
                if name == "--only" { only = Some(value); } else { result.language = Some(value); }
            }
            "--json" | "--fix" | "--dry-run" | "--strict" | "--facts" | "--build-routes" | "--grow" if cut.is_none() => match name.as_str() { "--json" => result.json = true, "--fix" => result.fix = true, "--dry-run" => result.dry_run = true, "--strict" => result.strict = true, "--facts" => result.facts = true, "--grow" => result.grow = true, _ => result.build_routes = true },
            _ => return Err(both("errorOption", &[("option", argument.clone())])),
        }
        index += 1;
    }
    if result.build_routes {
        if let Some(conflict) = seen.iter().find(|name| !["--build-routes", "--json", "--language"].contains(&name.as_str())) { return Err(both("errorOption", &[("option", conflict.clone())])); }
    }
    if result.grow {
        if let Some(conflict) = seen.iter().find(|name| !["--grow", "--json", "--dry-run", "--language"].contains(&name.as_str())) { return Err(both("errorOption", &[("option", conflict.clone())])); }
        return Ok(result);
    }
    if result.dry_run && !result.fix { return Err(both("errorDryRun", &[])); }
    if let Some(list) = only {
        let known = areas();
        let mut chosen: Vec<String> = Vec::new();
        for area in list.split(',').filter(|area| !area.is_empty()) {
            if !known.contains(&area) || area == "doctor" { return Err(both("errorArea", &[("area", area.to_owned()), ("known", known.iter().filter(|row| **row != "doctor").copied().collect::<Vec<_>>().join(", "))])); }
            if !chosen.iter().any(|row| row == area) { chosen.push(area.to_owned()); }
        }
        result.only = Some(chosen);
    }
    Ok(result)
}

/// 🗣️ Chooses the output languages: the request, else the language protocol result; when none is chosen both languages are printed, because no language is assumed.
pub fn languages(requested: Option<&str>, chosen: Option<&'static str>) -> Result<Vec<&'static str>, String> {
    match requested {
        Some("en") => Ok(vec!["en"]),
        Some("de") => Ok(vec!["de"]),
        Some(_) => Err(format!("{}\n{}", text("en", "errorValue", &[("option", "--language".into())]), text("de", "errorValue", &[("option", "--language".into())]))),
        None => Ok(chosen.map_or_else(|| vec!["en", "de"], |language| vec![language])),
    }
}
