//! 🎚️ Bounded window-scoped media ports over the app-channel wire.

const MARKER: &str = "#window-config=";
const MAX_BYTES: usize = 4096;
const MAX_WINDOW_BYTES: usize = 2048;

fn valid_window(window: &str) -> bool {
    !window.is_empty() && window.len() <= MAX_WINDOW_BYTES && window.chars().count() <= 512 && !window.chars().any(char::is_control)
}

/// 🧭️ Parses an ordinary or window-qualified media output port.
pub fn parse_media_export_port(input: &str) -> Result<(&str, Option<(&str, u64)>), &'static str> {
    if input.is_empty() || input.len() > MAX_BYTES { return Err("media-export.port-length"); }
    let Some((port, suffix)) = input.split_once(MARKER) else { return Ok((input, None)); };
    let Some((number, window)) = suffix.split_once(':') else { return Err("media-export.scope"); };
    if port.is_empty() { return Err("media-export.scope"); }
    if number.is_empty() || number.len() > 20 || (number.len() > 1 && number.starts_with('0')) || !number.bytes().all(|byte| byte.is_ascii_digit()) { return Err("media-export.generation"); }
    let generation = number.parse::<u64>().map_err(|_| "media-export.scope")?;
    if !valid_window(window) { return Err("media-export.scope"); }
    Ok((port, Some((window, generation))))
}

/// 📎️ Qualifies a declared port with its window and configuration generation.
pub fn qualify_media_export_port(port: &str, window: &str, generation: u64) -> Result<String, &'static str> {
    if port.is_empty() || port.len() > MAX_BYTES || port.contains(MARKER) || !valid_window(window) { return Err("media-export.scope"); }
    let output = format!("{port}{MARKER}{generation}:{window}");
    if output.len() > MAX_BYTES { return Err("media-export.port-length"); }
    Ok(output)
}
