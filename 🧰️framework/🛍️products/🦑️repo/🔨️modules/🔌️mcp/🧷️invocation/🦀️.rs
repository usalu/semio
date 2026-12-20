//! 🧷️ Validates build tool inputs and constructs shell-independent child arguments.

use super::{BuildPolicy, BuildTool, Schema};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default, Debug)]
pub struct BuildInvocation {
    pub argv: Vec<String>,
    pub environment: BTreeMap<String, String>,
    pub agent: String,
    pub build_tool: String,
    pub pressure_history: bool,
}

struct Pattern {
    classes: &'static [u8; 256],
    width: usize,
    transitions: &'static [u16],
    accepting: &'static [bool],
}

fn compiled(pattern: &str) -> Option<&'static Pattern> {
    include!(concat!(env!("OUT_DIR"), "/build-patterns.rs"))
}

fn policy_pattern(pattern: &str, value: &str) -> bool {
    if pattern.is_empty() { return true; }
    let Some(pattern) = compiled(pattern) else { return false; };
    let mut state = 0;
    for byte in value.bytes() {
        let class = usize::from(pattern.classes[usize::from(byte)]);
        state = usize::from(pattern.transitions[state * pattern.width + class]);
    }
    pattern.accepting[state]
}

fn fleet_path(path: &str) -> bool {
    let bytes = path.as_bytes();
    let drive = bytes.get(1) == Some(&b':') && bytes.first().is_some_and(u8::is_ascii_alphabetic);
    !drive && !path.contains('\\') && !bytes.iter().any(u8::is_ascii_control)
        && path.split('/').all(|segment| !matches!(segment, "" | "." | ".."))
}

fn word(name: &str, value: &Value, schema: &Schema, limit: usize) -> Result<String, String> {
    let value = value.as_str().ok_or_else(|| format!("{name} must be a string"))?;
    if value.is_empty() || value.len() > limit || (schema.max_length != 0 && value.encode_utf16().count() as u64 > schema.max_length) || value.contains(['\0', '\r', '\n']) {
        return Err(format!("{name} must be a non-empty string without control characters, at most {limit} bytes"));
    }
    if !schema.enumeration.is_empty() && !schema.enumeration.iter().any(|v| v == value) {
        return Err(format!("{name} must be one of {}", schema.enumeration.join(", ")));
    }
    if !policy_pattern(&schema.pattern, value) {
        return Err(format!("{name} does not match {}", schema.pattern));
    }
    Ok(value.into())
}

impl BuildTool {
    /// 📝️ Resolves one call from its JSON text, so a caller needs no JSON library.
    pub fn plan_text(&self, arguments: &str, policy: &BuildPolicy) -> Result<BuildInvocation, String> {
        self.plan(&serde_json::from_str::<Value>(arguments).map_err(|error| error.to_string())?, policy)
    }

    /// 🧭️ Resolves one call using the same ordered inputs that describe the tool on the wire.
    pub fn plan(&self, arguments: &Value, policy: &BuildPolicy) -> Result<BuildInvocation, String> {
        let arguments = arguments.as_object().ok_or("arguments must be a JSON object")?;
        let schema = &self.schema.input_schema;
        let unknown: Vec<_> = arguments.keys().filter(|key| !schema.properties.contains_key(*key)).cloned().collect();
        if !unknown.is_empty() {
            return Err(format!("unknown arguments: {} (accepted: {})", unknown.join(", "), schema.properties.keys().cloned().collect::<Vec<_>>().join(", ")));
        }
        if let Some((name,_))=arguments.iter().find(|(_,value)|value.is_null()) {
            return Err(format!("{name} must not be null"));
        }
        if let Some(conflict) = schema.not.as_ref().and_then(|excluded|
            excluded.any_of.iter().find(|pair|pair.required.iter().all(|name|arguments.get(name).and_then(Value::as_bool)==Some(true)))) {
            return Err(format!("{} cannot both be true", conflict.required.join(" and ")));
        }
        if self.remote.is_some() && arguments.contains_key("headroom_megabytes") && arguments.get("worker").and_then(Value::as_str) != Some("any") {
            return Err("headroom_megabytes requires worker any".into());
        }
        let mut invocation = BuildInvocation::default();
        if self.operation=="capacity"&&self.subcommand=="status"&&self.remote.is_none(){
            if let Some(history)=arguments.get("pressure_history"){
                invocation.pressure_history=history.as_bool().ok_or("pressure_history must be true or false")?;
                if invocation.pressure_history&&!self.native{return Err("native Warden pressure history is unavailable".into());}
            }
            if arguments.get("charges").and_then(Value::as_bool)==Some(true)&&!self.native{
                return Err("native capacity charges are unavailable".into());
            }
        }
        invocation.argv.push(self.operation.clone());
        if !self.subcommand.is_empty() { invocation.argv.push(self.subcommand.clone()); }
        if let Some(id) = &self.remote {
            invocation.argv.extend(id.split_whitespace().map(str::to_owned));
            invocation.environment.insert("SEMIO_FLEET_RUN_WIRE".into(), "1".into());
        }
        if !self.priority.is_empty() { invocation.environment.insert(policy.priority.variable.clone(), self.priority.clone()); }
        let mut flags = Vec::new();
        let mut trailing = Vec::new();
        let limit = policy.limits.max_argument_bytes;
        for input in &self.inputs {
            let name = &input.name;
            let property = &schema.properties[name];
            let value = arguments.get(name).or_else(|| {
                if input.flag.is_empty() || !input.variable.is_empty() { None } else { property.default_value.as_ref() }
            });
            let Some(value) = value else {
                if schema.required.contains(name) { return Err(format!("{name} is required")); }
                continue;
            };
            match property.kind.as_str() {
                "array" => {
                    if !input.remote_list.is_empty() {
                        let values = value.as_array().filter(|values| (property.min_items..=property.max_items).contains(&(values.len() as u64)))
                            .ok_or_else(|| format!("{name} must be an array of {} to {} strings", property.min_items, property.max_items))?;
                        let mut item = property.items.as_deref().expect("remote array items").clone();
                        if input.remote_list == "paths" { item.pattern.clear(); }
                        for value in values {
                            let path = word(name, value, &item, limit)?;
                            if input.remote_list == "paths" && !fleet_path(&path) { return Err(format!("{name} requires checkout-relative paths")); }
                            trailing.push(path);
                        }
                        continue;
                    }
                    let values = value.as_array().filter(|v| !v.is_empty()).ok_or_else(|| format!("{name} must be a non-empty array of strings"))?;
                    if input.argv && values.len() > policy.limits.max_arguments {
                        return Err(format!("{name} must be an array of 1 to {} strings", policy.limits.max_arguments));
                    }
                    let item = property.items.as_ref().ok_or_else(|| format!("{name} has no item schema"))?;
                    let words = values.iter().map(|v| {
                        if input.argv && item.min_length == 0 && v.as_str() == Some("") { Ok(String::new()) }
                        else { word(name, v, item, limit) }
                    }).collect::<Result<Vec<_>, _>>()?;
                    if input.argv {
                        trailing.push("--".into());
                        trailing.extend(words);
                    } else {
                        let mut seen = BTreeSet::new();
                        if words.iter().any(|w| w.contains(',') || !seen.insert(w)) {
                            return Err(format!("{name} holds an empty, repeated, unsupported or unsafe item"));
                        }
                        flags.push(format!("{}={}", input.flag, words.join(",")));
                    }
                }
                "boolean" => {
                    if value.as_bool().ok_or_else(|| format!("{name} must be true or false"))? { flags.push(input.flag.clone()); }
                }
                "integer" => {
                    let n = value.as_i64().ok_or_else(|| format!("{name} must be an integer"))?;
                    if property.minimum.is_some_and(|min| n < min) || property.maximum.is_some_and(|max| n > max) {
                        return Err(format!("{name} is outside its range"));
                    }
                    flags.push(format!("{}={n}", input.flag));
                }
                "string" => {
                    let value = word(name, value, property, limit)?;
                    if (input.separate || (input.positional && property.pattern.is_empty())) && value.starts_with('-') {
                        return Err(format!("{name} must not start with -"));
                    }
                    if input.positional {
                        invocation.argv.push(value + &input.suffix);
                    } else if !input.variable.is_empty() {
                        if input.flag == "--tool" { invocation.build_tool.clone_from(&value); }
                        invocation.environment.insert(input.variable.clone(), value);
                    } else if input.agent {
                        invocation.agent = value;
                    } else if input.separate {
                        flags.extend([input.flag.clone(), value]);
                    } else {
                        flags.push(format!("{}={value}", input.flag));
                    }
                }
                kind => return Err(format!("unsupported {name} schema type {kind}")),
            }
        }
        if !self.any_of.is_empty() && !self.any_of.iter().any(|group| group.iter().all(|name| arguments.contains_key(name))) {
            return Err(format!("one of {} is required", self.any_of.iter().map(|g| g.join("+")).collect::<Vec<_>>().join(", ")));
        }
        for (flag, value) in &self.bound {
            if invocation.pressure_history&&flag=="--json"{continue;}
            if value.as_bool() == Some(true) { invocation.argv.push(flag.clone()); }
            if let Some(text) = value.as_str() { invocation.argv.push(format!("{flag}={text}")); }
        }
        invocation.argv.extend(flags);
        if self.remote.is_some() && !trailing.is_empty() { invocation.argv.push("--".into()); }
        invocation.argv.extend(trailing);
        Ok(invocation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neutral_build_invocations() {
        let cases: Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🏗️build-surface.json")).unwrap();
        let surface = crate::BuildSurface::embedded().unwrap();
        for case in cases["vectors"].as_array().unwrap() {
            let tool = surface.tools.iter().find(|t| t.schema.name == case["tool"].as_str().unwrap()).unwrap();
            let result = tool.plan(&case["arguments"], &surface.policy);
            assert_eq!(result.is_ok(), case["valid"], "{}: {result:?}", case["id"]);
            if let Some(expected) = case["error"].as_str() {
                assert_eq!(result.as_ref().unwrap_err(), expected, "{}", case["id"]);
            }
            if let Ok(result) = result {
                assert_eq!(serde_json::json!(result.argv), case["argv"], "{}", case["id"]);
                if let Some(expected) = case.get("environment") { assert_eq!(serde_json::json!(result.environment), *expected, "{}", case["id"]); }
                if let Some(expected) = case["agent"].as_str() { assert_eq!(result.agent, expected, "{}", case["id"]); }
            }
        }
    }
}
