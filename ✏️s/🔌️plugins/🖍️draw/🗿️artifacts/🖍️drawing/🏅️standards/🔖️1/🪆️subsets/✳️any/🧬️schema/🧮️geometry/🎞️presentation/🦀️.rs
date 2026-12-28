//! 🎞️ Presentation mode: the pages of a drawing and the ephemeral page state its keys and pointer zones drive. Nothing here
//! is stored in a document. Twin of `🟦️.ts`.

/// 📐️ Screen margin around a presented page, in CSS pixels per side.
pub const PRESENTATION_PADDING_PX: f64 = 24.0;

/// 🕹️ What a presenter asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresentationEvent {
    Start(usize),
    Next,
    Previous,
    First,
    Last,
    GoTo(usize),
    Exit,
}

/// 🗂️ The pages `[x0, y0, x1, y1]`: every artboard `[x, y, width, height]` in order, else the whole drawing, else none.
pub fn presentation_pages(artboards: &[[f64; 4]], drawing: Option<[f64; 4]>) -> Vec<[f64; 4]> {
    let usable = |page: &[f64; 4]| page.iter().all(|value| value.is_finite()) && page[2] >= page[0] && page[3] >= page[1];
    let pages: Vec<_> = artboards.iter().map(|&[x, y, width, height]| [x, y, x + width, y + height]).filter(usable).collect();
    if pages.is_empty() { drawing.into_iter().filter(usable).collect() } else { pages }
}

/// 🔀️ The shown page after `event`, `None` while not presenting. The ends hold, and a page count that shrank meanwhile
/// clamps the page.
pub fn presentation_step(page: Option<usize>, pages: usize, event: PresentationEvent) -> Option<usize> {
    let last = pages.checked_sub(1)?;
    if let PresentationEvent::Start(at) = event {
        return Some(at.min(last));
    }
    let page = page?.min(last);
    match event {
        PresentationEvent::Next => Some((page + 1).min(last)),
        PresentationEvent::Previous => Some(page.saturating_sub(1)),
        PresentationEvent::First => Some(0),
        PresentationEvent::Last => Some(last),
        PresentationEvent::GoTo(at) => Some(at.min(last)),
        PresentationEvent::Start(_) | PresentationEvent::Exit => None,
    }
}

/// ⌨️ The event of a DOM key name; `None` leaves the key alone.
pub fn presentation_key(key: &str, shift: bool) -> Option<PresentationEvent> {
    Some(match key {
        " " if shift => PresentationEvent::Previous,
        " " | "Enter" | "ArrowRight" | "ArrowDown" | "PageDown" => PresentationEvent::Next,
        "Backspace" | "ArrowLeft" | "ArrowUp" | "PageUp" => PresentationEvent::Previous,
        "Home" => PresentationEvent::First,
        "End" => PresentationEvent::Last,
        "Escape" => PresentationEvent::Exit,
        _ => return None,
    })
}

/// 👆️ A release at `x` of a surface `width` wide: the left third and the secondary button go back, the rest goes on.
pub fn presentation_pointer(x: f64, width: f64, button: i16) -> Option<PresentationEvent> {
    match button {
        0 if x < width / 3.0 => Some(PresentationEvent::Previous),
        0 => Some(PresentationEvent::Next),
        2 => Some(PresentationEvent::Previous),
        _ => None,
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
