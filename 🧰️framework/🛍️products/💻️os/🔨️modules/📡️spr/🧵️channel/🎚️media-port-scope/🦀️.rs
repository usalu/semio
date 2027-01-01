//! 🎚️ Bounds and decodes the owning window stamp carried by a media export port.
const MARKER: &str = "#window-config=";
const MAX_PORT_BYTES: usize = 4096;
const MAX_WINDOW_BYTES: usize = 2048;
const MAX_WINDOW_SCALARS: usize = 512;

fn valid_window(window: &str) -> bool {
    window.len() <= MAX_WINDOW_BYTES
        && (1..=MAX_WINDOW_SCALARS).contains(&window.chars().count())
        && !window.chars().any(char::is_control)
}

/// 🧭️ Splits a media port and its exact optional window configuration stamp.
pub fn parse_media_export_port(input: &str) -> Result<(&str, Option<(&str, u64)>), &'static str> {
    if input.is_empty() || input.len() > MAX_PORT_BYTES {
        return Err("media-export.port-length");
    }
    let Some((port, suffix)) = input.split_once(MARKER) else {
        return Ok((input, None));
    };
    let (generation, window) = suffix.split_once(':').ok_or("media-export.scope")?;
    if port.is_empty() || !valid_window(window) {
        return Err("media-export.scope");
    }
    match generation.as_bytes() {
        [b'0'] => {}
        [b'1'..=b'9', digits @ ..] if digits.len() < 20 && digits.iter().all(u8::is_ascii_digit) => {}
        _ => return Err("media-export.generation"),
    }
    let generation = generation.parse::<u64>().map_err(|_| "media-export.scope")?;
    Ok((port, Some((window, generation))))
}

/// 📎️ Carries an exact window and generation on the declared media output port.
pub fn qualify_media_export_port(port: &str, window: &str, generation: u64) -> Result<String, &'static str> {
    if port.is_empty() || port.len() > MAX_PORT_BYTES || port.contains(MARKER) || !valid_window(window) {
        return Err("media-export.scope");
    }
    let qualified = format!("{port}{MARKER}{generation}:{window}");
    (qualified.len() <= MAX_PORT_BYTES).then_some(qualified).ok_or("media-export.port-length")
}

