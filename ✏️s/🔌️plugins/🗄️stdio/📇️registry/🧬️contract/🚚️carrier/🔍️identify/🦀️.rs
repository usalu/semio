//! 🔍️ Names the single stdio dialect a raw file is, from magic bytes or structure; every file has at most one answer.

use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_schema::Confidence;

const fn dialect(artifact_kind: &'static str, standard: &'static str) -> Dialect {
    Dialect { artifact_kind, standard: StandardId(standard), subset: SubsetId("*") }
}

macro_rules! dialects {
    ($($name:ident = $kind:literal, $standard:literal;)*) => { $(
        #[doc = concat!("🪪️ `", $kind, "@", $standard, "/*`")]
        pub const $name: Dialect = dialect($kind, $standard);
    )* };
}

dialects! {
    AVI = "s.stdio.avi", "1.0";
    BCF = "s.stdio.bcf", "2.1";
    BINARY = "s.stdio.binary", "raw";
    BMP = "s.stdio.bmp", "v3";
    CSV = "s.stdio.csv", "rfc4180";
    DEFLATE = "s.stdio.deflate", "rfc1950";
    DOCX = "s.stdio.docx", "ecma-376";
    DWG_AC1018 = "s.stdio.dwg", "ac1018";
    DWG_AC1024 = "s.stdio.dwg", "ac1024";
    DXF = "s.stdio.dxf", "r12";
    EPW = "s.stdio.epw", "energyplus";
    GIF_87A = "s.stdio.gif", "87a";
    GIF_89A = "s.stdio.gif", "89a";
    GLTF = "s.stdio.gltf", "2.0";
    HTML = "s.stdio.html", "5";
    IFC_2X3 = "s.stdio.ifc", "2x3";
    IFC_4 = "s.stdio.ifc", "4";
    IFC_4X3 = "s.stdio.ifc", "4x3";
    JPG = "s.stdio.jpg", "jfif-1.01";
    JSON = "s.stdio.json", "rfc8259";
    LAS = "s.stdio.las", "1.0";
    MD = "s.stdio.md", "commonmark";
    MP3 = "s.stdio.mp3", "mpeg1-layer3";
    MP4 = "s.stdio.mp4", "isobmff";
    OBJ = "s.stdio.obj", "3.0";
    PDF_14 = "s.stdio.pdf", "1.4";
    PDF_17 = "s.stdio.pdf", "1.7";
    PLY = "s.stdio.ply", "1.0";
    PNG = "s.stdio.png", "1.2";
    PPTX = "s.stdio.pptx", "ecma-376";
    STEP = "s.stdio.step", "ap214";
    STL = "s.stdio.stl", "ascii";
    SVG = "s.stdio.svg", "1.1";
    TIFF = "s.stdio.tiff", "6.0";
    TSV = "s.stdio.tsv", "iana";
    TXT = "s.stdio.txt", "utf-8";
    WAV = "s.stdio.wav", "riff-pcm";
    XLSX = "s.stdio.xlsx", "ecma-376";
    XML = "s.stdio.xml", "1.0";
    ZIP = "s.stdio.zip", "2.0";
}

/// 🔎️ Longest prefix a structural text test reads.
const TEXT_WINDOW: usize = 64 * 1024;
/// 🗂️ Most archive entries inspected to tell the zip based formats apart.
const ZIP_ENTRIES: usize = 4096;

/// 💾️ The dialect of a binary file. `None` leaves it to the format that owns the signature; any other unknown content is the raw
/// binary dialect at low confidence.
pub fn binary(bytes: &[u8]) -> Option<(Dialect, Confidence)> {
    use Confidence::{High, Low, Medium};
    let at = |offset: usize, magic: &[u8]| bytes.get(offset..offset + magic.len()) == Some(magic);
    let found = if at(0, b"\x89PNG\r\n\x1a\n") {
        (PNG, High)
    } else if at(0, b"\xff\xd8\xff") {
        (JPG, High)
    } else if at(0, b"GIF87a") {
        (GIF_87A, High)
    } else if at(0, b"GIF89a") {
        (GIF_89A, High)
    } else if at(0, b"BM") && at(6, &[0, 0, 0, 0]) && bytes.len() >= 26 {
        (BMP, High)
    } else if at(0, b"II*\0") || at(0, b"MM\0*") {
        (TIFF, High)
    } else if at(0, b"%PDF-1.") {
        (if matches!(bytes.get(7), Some(b'0'..=b'4')) { PDF_14 } else { PDF_17 }, High)
    } else if at(0, b"%PDF-2.") {
        (PDF_17, Low)
    } else if at(0, b"PK\x03\x04") || at(0, b"PK\x05\x06") {
        return zip(bytes);
    } else if at(0, b"AC1018") {
        (DWG_AC1018, High)
    } else if at(0, b"AC1021") || at(0, b"AC1024") || at(0, b"AC1027") || at(0, b"AC1032") {
        (DWG_AC1024, High)
    } else if at(0, b"LASF") {
        (LAS, High)
    } else if at(0, b"RIFF") && at(8, b"AVI ") {
        (AVI, High)
    } else if at(0, b"RIFF") && at(8, b"WAVE") {
        (WAV, High)
    } else if at(4, b"ftyp") {
        (MP4, High)
    } else if at(0, b"glTF") {
        (GLTF, High)
    } else if at(0, b"ply\n") || at(0, b"ply\r\n") {
        (PLY, High)
    } else if at(0, b"SQLite format 3\0") {
        return None;
    } else if let Some(confidence) = mp3(bytes) {
        (MP3, confidence)
    } else if stl_binary(bytes) {
        (STL, High)
    } else if bytes.len() > 6 && bytes[0] == 0x78 && u16::from_be_bytes([bytes[0], bytes[1]]) % 31 == 0 && bytes[1] & 0x20 == 0 {
        (DEFLATE, Medium)
    } else {
        (BINARY, Low)
    };
    Some(found)
}

fn stl_binary(bytes: &[u8]) -> bool {
    let Some(count) = bytes.get(80..84).map(|count| u32::from_le_bytes([count[0], count[1], count[2], count[3]]) as u64) else { return false };
    count > 0 && 84 + count * 50 == bytes.len() as u64
}

/// 🎵️ Length of the MPEG-1 layer III frame a header announces.
fn mp3_frame(header: &[u8]) -> Option<usize> {
    let [0xff, second, third, _] = *header.first_chunk::<4>()? else { return None };
    if second & 0xfe != 0xfa {
        return None;
    }
    let bitrate = [0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 0][usize::from(third >> 4)];
    let rate = [44_100, 48_000, 32_000, 0][usize::from((third >> 2) & 3)];
    (bitrate != 0 && rate != 0).then(|| 144 * bitrate * 1000 / rate + usize::from((third >> 1) & 1))
}

fn mp3(bytes: &[u8]) -> Option<Confidence> {
    if let Some([b'I', b'D', b'3', 2..=4, revision, _, size @ ..]) = bytes.first_chunk::<10>() {
        return (*revision != 0xff && size.iter().all(|byte| byte & 0x80 == 0)).then_some(Confidence::High);
    }
    let length = mp3_frame(bytes)?;
    Some(if bytes.get(length..).and_then(mp3_frame).is_some() { Confidence::High } else { Confidence::Low })
}

/// 🎒️ Entry names of a zip central directory, bounded in count.
fn zip_names(bytes: &[u8]) -> Option<Vec<&[u8]>> {
    let word = |at: usize| bytes.get(at..at + 2).map(|b| usize::from(u16::from_le_bytes([b[0], b[1]])));
    let long = |at: usize| bytes.get(at..at + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize);
    let floor = bytes.len().saturating_sub(65_557);
    let end = (floor..=bytes.len().checked_sub(22)?).rev().find(|&at| bytes.get(at..at + 4) == Some(b"PK\x05\x06"))?;
    let count = word(end + 10)?.min(ZIP_ENTRIES);
    let mut at = long(end + 16)?;
    let mut names = Vec::with_capacity(count);
    for _ in 0..count {
        if bytes.get(at..at.checked_add(4)?) != Some(b"PK\x01\x02") {
            return None;
        }
        let (name, extra, comment) = (word(at + 28)?, word(at + 30)?, word(at + 32)?);
        names.push(bytes.get(at + 46..at + 46 + name)?);
        at += 46 + name + extra + comment;
    }
    Some(names)
}

/// 🗜️ The zip based formats by their required parts. An InDesign package belongs to its own owner; a damaged archive stays zip.
fn zip(bytes: &[u8]) -> Option<(Dialect, Confidence)> {
    let Some(names) = zip_names(bytes) else { return Some((ZIP, Confidence::Low)) };
    let has = |wanted: &[u8]| names.iter().any(|name| *name == wanted);
    if has(b"designmap.xml") {
        return None;
    }
    let dialect = if has(b"word/document.xml") {
        DOCX
    } else if has(b"xl/workbook.xml") {
        XLSX
    } else if has(b"ppt/presentation.xml") {
        PPTX
    } else if has(b"bcf.version") {
        BCF
    } else {
        ZIP
    };
    Some((dialect, Confidence::High))
}

/// 📝️ The dialect of a text file; an input that could be several things answers once, at low confidence.
pub fn text(text: &str) -> Option<(Dialect, Confidence)> {
    use Confidence::{High, Low, Medium};
    let whole = text.strip_prefix('\u{feff}').unwrap_or(text).trim();
    if whole.is_empty() || whole.contains('\0') {
        return None;
    }
    let mut cut = whole.len().min(TEXT_WINDOW);
    while !whole.is_char_boundary(cut) {
        cut -= 1;
    }
    let head = &whole[..cut];
    if head.starts_with("ISO-10303-21") {
        return Some(part21(head));
    }
    if head.starts_with('<') {
        if let Some(found) = markup(head) {
            return Some(found);
        }
    }
    let closed = |open: char, close: char| whole.starts_with(open) && whole.ends_with(close);
    if closed('{', '}') || closed('[', ']') {
        let gltf = whole.starts_with('{') && whole.contains("\"asset\"") && whole.contains("\"version\"");
        return Some((if gltf { GLTF } else { JSON }, High));
    }
    if whole.starts_with('{') {
        return Some((JSON, Low));
    }
    let lines: Vec<&str> = head.lines().map(str::trim_end).filter(|line| !line.trim().is_empty()).take(200).collect();
    if dxf(&lines) {
        return Some((DXF, High));
    }
    if head.starts_with("LOCATION,") {
        return Some((EPW, High));
    }
    if head.starts_with("solid") && (head.contains("facet") || head.contains("endsolid")) {
        return Some((STL, High));
    }
    if let Some(confidence) = obj(&lines) {
        return Some((OBJ, confidence));
    }
    if idf(&lines) {
        return None;
    }
    if columns(&lines, '\t') {
        return Some((TSV, Low));
    }
    if markdown(&lines) {
        return Some((MD, if lines.first().is_some_and(|line| heading(line)) { Medium } else { Low }));
    }
    if columns(&lines, ',') {
        return Some((CSV, Low));
    }
    Some((TXT, Low))
}

fn part21(head: &str) -> (Dialect, Confidence) {
    let schema = head.find("FILE_SCHEMA").map(|at| head[at..].split(';').next().unwrap_or("").to_ascii_uppercase()).unwrap_or_default();
    if schema.contains("IFC4X3") {
        (IFC_4X3, Confidence::High)
    } else if schema.contains("IFC4") {
        (IFC_4, Confidence::High)
    } else if schema.contains("IFC2X3") {
        (IFC_2X3, Confidence::High)
    } else if ["AUTOMOTIVE_DESIGN", "CONFIG_CONTROL", "AP2"].iter().any(|name| schema.contains(name)) {
        (STEP, Confidence::High)
    } else {
        (STEP, Confidence::Medium)
    }
}

/// 📰️ The root element of a markup document decides between SVG, HTML and XML.
fn markup(head: &str) -> Option<(Dialect, Confidence)> {
    let declared = head.starts_with("<?xml");
    let mut rest = head;
    loop {
        rest = rest.trim_start();
        let skip = if rest.starts_with("<!--") {
            "-->"
        } else if rest.starts_with("<?") {
            "?>"
        } else if rest.starts_with("<!") {
            if rest.get(..14).is_some_and(|start| start.eq_ignore_ascii_case("<!doctype html")) {
                return Some((HTML, Confidence::High));
            }
            ">"
        } else {
            break;
        };
        rest = &rest[rest.find(skip)? + skip.len()..];
    }
    let name: &str = rest.strip_prefix('<')?.split(|c: char| c.is_whitespace() || c == '>' || c == '/').next()?;
    if !name.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_') {
        return None;
    }
    let local = name.rsplit(':').next().unwrap_or(name);
    Some(if local == "svg" {
        (SVG, Confidence::High)
    } else if local.eq_ignore_ascii_case("html") {
        (HTML, Confidence::High)
    } else {
        (XML, if declared { Confidence::High } else { Confidence::Medium })
    })
}

fn dxf(lines: &[&str]) -> bool {
    let mut pairs = lines.chunks_exact(2).map(|pair| (pair[0].trim(), pair[1].trim())).skip_while(|(code, _)| *code == "999");
    matches!(pairs.next(), Some(("0", "SECTION")))
}

fn obj(lines: &[&str]) -> Option<Confidence> {
    let (mut vertices, mut faces) = (false, false);
    for line in lines {
        let mut words = line.split_whitespace();
        match words.next()? {
            "v" => {
                if words.take(3).filter(|word| word.parse::<f64>().is_ok()).count() != 3 {
                    return None;
                }
                vertices = true;
            }
            "f" => faces = true,
            "vt" | "vn" | "vp" | "l" | "p" | "o" | "g" | "s" | "mtllib" | "usemtl" => {}
            word if word.starts_with('#') => {}
            _ => return None,
        }
    }
    vertices.then_some(if faces { Confidence::High } else { Confidence::Medium })
}

/// ⚡️ EnergyPlus input data belongs to its own owner and must not read as a table.
fn idf(lines: &[&str]) -> bool {
    lines.iter().any(|line| {
        let line = line.trim_start();
        line.get(..8).is_some_and(|start| start.eq_ignore_ascii_case("version,")) && line.split('!').next().is_some_and(|code| code.trim_end().ends_with(';'))
    })
}

fn columns(lines: &[&str], delimiter: char) -> bool {
    let count = |line: &str| {
        let mut quoted = false;
        line.chars().filter(|&c| {
            quoted ^= c == '"';
            c == delimiter && !quoted
        }).count()
    };
    let Some(first) = lines.first().map(|line| count(line)) else { return false };
    let complete = &lines[..lines.len().min(20)];
    first > 0 && complete.len() > 1 && complete.iter().all(|line| count(line) == first)
}

fn heading(line: &str) -> bool {
    let marks = line.len() - line.trim_start_matches('#').len();
    (1..=6).contains(&marks) && line[marks..].starts_with(' ')
}

fn markdown(lines: &[&str]) -> bool {
    lines.iter().any(|line| heading(line) || line.starts_with("```") || (line.contains("](") && line.contains('[')))
}
