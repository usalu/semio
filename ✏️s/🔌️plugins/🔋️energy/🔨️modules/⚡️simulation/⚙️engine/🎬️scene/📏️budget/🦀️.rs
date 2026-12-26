//! 📏️ A world window carries its scene as text pages of a fixed number: a larger building is written shorter first, and what still does not fit is left out and counted.
use semio_ui_locale::Locale;

/// 📦️ The mesh and instance text one world window was measured to carry (100 offices of six surfaces, 626 kB; 120 offices are refused).
pub const SCENE_BYTES: usize = 620_000;
const DECIMALS: usize = 4;

/// ✂️ The records of one JSON array, every number cut to a tenth of a millimetre.
fn records(array: &str) -> Vec<String> {
    let (mut found, mut record, mut depth, mut quoted, mut escaped, mut decimals) = (Vec::new(), String::new(), 0usize, false, false, None::<usize>);
    for letter in array.chars() {
        if quoted {
            record.push(letter);
            quoted = escaped || letter != '"';
            escaped = !escaped && letter == '\\';
            continue;
        }
        decimals = match (decimals, letter) {
            (_, '.') => Some(0),
            (Some(DECIMALS), '0'..='9') => continue,
            (Some(count), '0'..='9') => Some(count + 1),
            _ => None,
        };
        match letter {
            '"' => quoted = true,
            '{' | '[' => depth += 1,
            '}' | ']' => depth = depth.saturating_sub(1),
            _ => {}
        }
        if depth > 1 || (depth == 1 && letter == '}') {
            record.push(letter);
        }
        if depth == 1 && letter == '}' {
            found.push(std::mem::take(&mut record));
        }
    }
    found
}

/// 📐️ Fits both arrays into [`SCENE_BYTES`] and answers how many of their paired records were left out; a scene that fits stays as it is.
pub fn fit(meshes: &mut String, instances: &mut String) -> usize {
    if meshes.len() + instances.len() <= SCENE_BYTES {
        return 0;
    }
    let (shapes, placed) = (records(meshes), records(instances));
    let mut bytes = 4;
    let kept = shapes
        .iter()
        .zip(&placed)
        .take_while(|(shape, instance)| {
            bytes += shape.len() + instance.len() + 2;
            bytes <= SCENE_BYTES
        })
        .count();
    *meshes = format!("[{}]", shapes[..kept].join(","));
    *instances = format!("[{}]", placed[..kept].join(","));
    placed.len() - kept
}

/// 📣️ The line that says parts of the building are not drawn.
pub fn notice(left_out: usize, locale: Locale) -> Option<String> {
    (left_out > 0).then(|| match locale {
        Locale::En => format!("Large model: {left_out} parts are not drawn (hide zones to see others)"),
        Locale::De => format!("Großes Modell: {left_out} Teile sind nicht gezeichnet (Zonen ausblenden, um andere zu sehen)"),
    })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
