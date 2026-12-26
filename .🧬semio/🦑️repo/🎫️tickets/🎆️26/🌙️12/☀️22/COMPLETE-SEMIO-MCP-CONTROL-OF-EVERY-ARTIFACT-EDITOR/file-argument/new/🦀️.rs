//! 📎️ The `file` argument of a file-picking action: a command that declares the file drop port is called by an agent with the
//! file's content, which becomes what the shell hands the command after its dialog (`payload`, `name`). Without it and without
//! a `payload` the action is refused and names the argument, because an agent has no file dialog.

use semio_os_mcp_foundation::errors::{GatewayError, GatewayErrorCode};
use serde_json::{Map, Value, json};

fn refused(code: GatewayErrorCode, en: String, de: String) -> GatewayError {
    GatewayError::new(code, format!("{en} / {de}")).with_details(json!({ "argument": "file" }))
}

/// 📏️ Decoded length of canonical padded base64.
fn decoded_len(content: &str) -> Option<usize> {
    if content.len() % 4 != 0 || !content.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'=')) {
        return None;
    }
    let padding = content.bytes().rev().take_while(|byte| *byte == b'=').count();
    (padding <= 2).then(|| content.len() / 4 * 3 - padding)
}

/// 🧲️ Turns `file` into the command's `payload` and `name`, by the port the published input schema declares.
pub(crate) fn resolve(schema: &Value, input: Value) -> Result<Value, GatewayError> {
    let properties = &schema["properties"];
    // a picker declares where its file goes (`fileImport*`); an import command declares its drop port (`fileDrop*`)
    let [accept, bytes, text] = if properties["fileImport"].is_null() { ["fileDrop", "fileDropBytes", "fileDropText"] } else { ["fileImportAccept", "fileImportBytes", "fileImportText"] };
    let (Some(accept), Some(maximum)) = (properties[accept]["enum"].as_array(), properties[bytes]["maximum"].as_u64()) else { return Ok(input) };
    let as_text = !properties[text].is_null();
    let mut arguments = match input {
        Value::Object(arguments) => arguments,
        Value::Null => Map::new(),
        other => return Ok(other),
    };
    let accepted = accept.iter().filter_map(Value::as_str).collect::<Vec<_>>();
    let Some(file) = arguments.remove("file") else {
        if arguments.contains_key("payload") {
            return Ok(Value::Object(arguments));
        }
        let kinds = accepted.join(", ");
        return Err(refused(GatewayErrorCode::PreconditionFailed, format!("This action reads a file: pass the argument `file` {{name, content}} ({kinds})."), format!("Diese Aktion liest eine Datei: das Argument `file` {{name, content}} angeben ({kinds}).")));
    };
    let name = file["name"].as_str().unwrap_or_default().to_string();
    let media = file["mediaType"].as_str().unwrap_or("application/octet-stream").to_string();
    let content = file["content"].as_str().unwrap_or_default().to_string();
    let lower = name.to_lowercase();
    if !accepted.iter().any(|entry| if entry.starts_with('.') { lower.ends_with(&entry.to_lowercase()) } else { entry.eq_ignore_ascii_case(&media) }) {
        return Err(refused(GatewayErrorCode::InputInvalid, format!("`{name}` ({media}) is not taken; accepted: {}.", accepted.join(", ")), format!("`{name}` ({media}) wird nicht angenommen; angenommen: {}.", accepted.join(", "))));
    }
    let bytes = if as_text { Some(content.len()) } else { decoded_len(&content) };
    let Some(bytes) = bytes else {
        return Err(refused(GatewayErrorCode::InputInvalid, "`file.content` must be padded base64 for this format.".to_string(), "`file.content` muss für dieses Format aufgefülltes Base64 sein.".to_string()));
    };
    if bytes as u64 > maximum {
        return Err(refused(GatewayErrorCode::InputInvalid, format!("The file has {bytes} bytes; the limit is {maximum}."), format!("Die Datei hat {bytes} Bytes; die Grenze ist {maximum}.")));
    }
    let payload = if as_text { content } else { format!("data:{media};base64,{content}") };
    arguments.insert("payload".to_string(), Value::String(payload));
    arguments.insert("name".to_string(), Value::String(name));
    Ok(Value::Object(arguments))
}

/// 🧭️ The capability that takes the file of a picker: the command of the same app its `fileImport` argument names.
pub(crate) fn import_capability(schema: &Value, capability_id: &str) -> Option<String> {
    let command = schema["properties"]["fileImport"]["enum"].get(0)?.as_str()?;
    let (app, _) = capability_id.rsplit_once('.')?;
    Some(format!("{app}.{command}"))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
