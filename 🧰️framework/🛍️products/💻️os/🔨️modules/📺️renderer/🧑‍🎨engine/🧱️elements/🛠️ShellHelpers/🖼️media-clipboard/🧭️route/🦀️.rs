//! 🧭️ The one rule both renderers share for a pasted or dropped file: which declared media port imports it, decided by the
//! file's content, and where a paste lands. The TypeScript twin is `🟦️.ts`; `🧪️tests/🧫️fixtures/🔣️.json` binds them.
//!
//! <https://mimesniff.spec.whatwg.org/>

/// 👃️ How many leading bytes of a file decide its type.
pub const MEDIA_SNIFF_BYTES: usize = 4096;
/// 📕️ The PDF header may start anywhere before this offset.
pub const MEDIA_PDF_HEADER_WINDOW: usize = 1024;
pub const SVG_MEDIA_TYPE: &str = "image/svg+xml";

/// 🔌️ A command that imports media, the types it accepts and its byte limit per file. `maximum_count` is present when one
/// operation takes several files through the paged natural-file route.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaPort {
    pub action: String,
    pub mime_types: Vec<String>,
    pub maximum_bytes: u64,
    pub maximum_count: Option<u32>,
}

/// 🚏️ Where one file goes; `port` indexes the ports it was routed against.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MediaFileRoute {
    Import { mime_type: String, port: usize },
    TooLarge { mime_type: String, port: usize },
    Unrouted { mime_type: String },
}

/// 🖋️ Whether the text is an SVG document: an `svg` root after nothing but blanks, declarations and comments.
pub fn is_svg_markup(text: &str) -> bool {
    let mut rest = text.strip_prefix('\u{feff}').unwrap_or(text);
    let after = |value: &'_ str, end: &str| value.find(end).map(|at| at + end.len());
    loop {
        rest = rest.trim_start_matches([' ', '\t', '\r', '\n', '\x0c']);
        let skipped = if let Some(body) = rest.strip_prefix("<?") {
            after(body, "?>").map(|at| &body[at..])
        } else if let Some(body) = rest.strip_prefix("<!--") {
            after(body, "-->").map(|at| &body[at..])
        } else if rest.starts_with("<!") {
            let from = match (rest.find('['), rest.find('>')) {
                (Some(subset), Some(close)) if subset < close => rest[subset..].find(']').map(|at| subset + at),
                _ => Some(0),
            };
            from.and_then(|from| after(&rest[from..], ">").map(|at| &rest[from + at..]))
        } else {
            return ["<svg", "<svg:svg"].iter().any(|root| rest.strip_prefix(root).is_some_and(|tail| tail.starts_with([' ', '\t', '\r', '\n', '\x0c', '/', '>'])));
        };
        let Some(next) = skipped else { return false };
        rest = next;
    }
}

/// 🧬️ The media type the leading bytes show, or `None` for content none of the signatures describes.
pub fn media_content_type(head: &[u8]) -> Option<&'static str> {
    const SIGNATURES: [(&str, &[u8]); 4] = [("image/png", b"\x89PNG\r\n\x1a\n"), ("image/jpeg", b"\xff\xd8\xff"), ("image/gif", b"GIF87a"), ("image/gif", b"GIF89a")];
    if let Some((mime, _)) = SIGNATURES.iter().find(|(_, magic)| head.starts_with(magic)) {
        return Some(mime);
    }
    if head.starts_with(b"RIFF") && head.get(8..12) == Some(b"WEBP".as_slice()) {
        return Some("image/webp");
    }
    if is_svg_markup(&String::from_utf8_lossy(&head[..head.len().min(MEDIA_SNIFF_BYTES)])) {
        return Some(SVG_MEDIA_TYPE);
    }
    head.windows(5).take(MEDIA_PDF_HEADER_WINDOW).any(|window| window == b"%PDF-").then_some("application/pdf")
}

/// 🚏️ Where one file goes: its content decides the type, the declared type only when the content is unknown.
pub fn route_media_file(ports: &[MediaPort], declared_type: &str, size: u64, head: &[u8]) -> MediaFileRoute {
    let mime_type = media_content_type(head).unwrap_or(declared_type).to_owned();
    match ports.iter().position(|port| port.mime_types.contains(&mime_type)) {
        None => MediaFileRoute::Unrouted { mime_type },
        Some(port) if size > ports[port].maximum_bytes => MediaFileRoute::TooLarge { mime_type, port },
        Some(port) => MediaFileRoute::Import { mime_type, port },
    }
}

/// 🧺️ The accepted files of one action, in order.
#[derive(Debug, PartialEq, Eq)]
pub struct MediaGroup {
    pub port: usize,
    pub files: Vec<usize>,
}

/// 🧺️ Sorts the routes of several files, in order: the accepted ones by the action that takes them, the refused and the
/// unrouted ones by their position. Each file fails or succeeds on its own.
pub fn group_media_routes(ports: &[MediaPort], routes: &[MediaFileRoute]) -> (Vec<MediaGroup>, Vec<usize>, Vec<usize>) {
    let (mut groups, mut refused, mut unrouted) = (Vec::<MediaGroup>::new(), Vec::new(), Vec::new());
    for (index, route) in routes.iter().enumerate() {
        match route {
            MediaFileRoute::Unrouted { .. } => unrouted.push(index),
            MediaFileRoute::TooLarge { .. } => refused.push(index),
            MediaFileRoute::Import { port, .. } => match groups.iter_mut().find(|group| ports[group.port].action == ports[*port].action) {
                Some(group) => group.files.push(index),
                None => groups.push(MediaGroup { port: *port, files: vec![index] }),
            },
        }
    }
    (groups, refused, unrouted)
}

/// 📝️ Whether a paste follows the clipboard's text instead of its files: the text is still the retained fragment's text
/// lane, there is no file, the text is SVG markup a port takes, or nothing here takes files and there is text or a retained copy.
pub fn media_paste_takes_text(ports: &[MediaPort], retained_lane: Option<&str>, text: Option<&str>, file_count: usize, retained: bool) -> bool {
    let comparable = |value: &str| {
        let unified = value.replace("\r\n", "\n").replace('\r', "\n");
        unified.strip_suffix('\n').map(str::to_owned).unwrap_or(unified)
    };
    if file_count == 0 {
        return true;
    }
    if ports.is_empty() {
        return text.is_some() || retained;
    }
    let Some(text) = text else { return false };
    if retained_lane.is_some_and(|lane| comparable(lane) == comparable(text)) {
        return true;
    }
    ports.iter().any(|port| port.mime_types.iter().any(|mime| mime == SVG_MEDIA_TYPE)) && is_svg_markup(text)
}

/// 🎯️ The window point a paste lands on: the pointer while it is over the view `[x, y, width, height]`, its middle otherwise.
pub fn paste_client_point(pointer: Option<[f32; 2]>, view: [f32; 4]) -> [f32; 2] {
    let [x, y, width, height] = view;
    pointer.filter(|[px, py]| *px >= x && *py >= y && *px <= x + width && *py <= y + height).unwrap_or([x + width / 2.0, y + height / 2.0])
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
