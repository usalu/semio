//! 🧮️ PDF page editor content operators: text replacement, translation, resizing and path shifting inside page content.

use super::*;
use semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::schema::snapshot::{PdfContent, PDF_CONTENT_MAXIMUM_OPERATORS};
use semio_s_artifact_stdio_pdf_fonts::standards::v1_7::subsets::base::modules::fonts;

//#region 🧮️ContentOps
/// 🛡️ Preserves the existing graphics program and leaves the page's initial state available for new paint.
pub fn isolated_page_content(page: &PdfPage) -> Result<Vec<PdfOp>, Fault> {
    let mut depth = 0usize;
    let mut unguarded = false;
    for op in &page.content {
        match op {
            PdfOp::Save => depth += 1,
            PdfOp::Restore => depth = depth.checked_sub(1).ok_or_else(|| fault("unbalanced PDF graphics state"))?,
            _ if depth == 0 => unguarded = true,
            _ => {}
        }
    }
    if depth != 0 { return Err(fault("unbalanced PDF graphics state")); }
    let mut content = Vec::with_capacity(page.content.len() + usize::from(unguarded) * 2);
    if unguarded { content.push(PdfOp::Save); }
    content.extend(page.content.iter().cloned());
    if unguarded { content.push(PdfOp::Restore); }
    Ok(content)
}

/// 🔤️ The font resource that shows `text`, appending to `changes` what the document needs for it: an existing font, else standard Helvetica, else the embedded Unicode subset of the document, grown to cover the text. Text no available font can show correctly is refused.
pub fn ensure_font(snapshot: &PdfSnapshot, changes: &mut Vec<PdfMutation>, text: &str) -> Result<String, Fault> {
    refuse_shaping(text)?;
    let mut fonts = FontMeasurements::new(snapshot);
    let encodes = |codec: &fonts::FontCodec| lines(text).all(|line| codec.shows_text(line));
    let painted = painted_characters(text);
    let covers = |font: &PdfFont| fonts::embedding::embedded_characters(font).zip(painted.as_ref()).is_some_and(|((_, shown), wanted)| wanted.iter().all(|character| shown.contains(character)));
    let pending: Vec<PdfFont> = changes.iter().filter_map(|change| match change { PdfMutation::SetFont(change) => Some(change.font.clone()), _ => None }).collect();
    for font in &snapshot.fonts {
        if pending.iter().all(|changed| changed.id != font.id) && fonts.codec(&font.id).is_some_and(encodes) {
            map_unicode(&mut fonts, changes, &font.id, text);
            return Ok(font.id.clone());
        }
    }
    for font in &pending {
        let shown = if fonts::embedding::embedded_characters(font).is_some() { covers(font) } else { fonts.font_codec(font).as_ref().is_some_and(encodes) };
        if shown { return Ok(font.id.clone()); }
    }
    let helvetica = PdfFont::standard(fresh_font(snapshot, changes), "Helvetica");
    if fonts.font_codec(&helvetica).as_ref().is_some_and(encodes) {
        let id = helvetica.id.clone();
        changes.push(PdfMutation::SetFont(SetFont { font: helvetica, index: None }));
        return Ok(id);
    }
    embed(snapshot, changes, "Helvetica", None, text)
}

/// 🔁️ The font resource that shows `text` in place of the text a run shows with font `id`: the same font when it can, an embedded subset grown to cover the text, or, for a standard font without a program and for a right-to-left line the font could not be read back from, an embedded subset in the same style. Text that a font embedded by another program lacks glyphs for is refused.
pub fn font_for_edit(snapshot: &PdfSnapshot, changes: &mut Vec<PdfMutation>, id: &str, text: &str) -> Result<String, Fault> {
    font_for_edit_measured(&mut FontMeasurements::new(snapshot), changes, id, text)
}

/// 🔡️ Reuses the original snapshot's cached codecs while staging font changes.
pub fn font_for_edit_measured(fonts: &mut FontMeasurements<'_>, changes: &mut Vec<PdfMutation>, id: &str, text: &str) -> Result<String, Fault> {
    refuse_shaping(text)?;
    let snapshot = fonts.snapshot();
    let Some(font) = staged_font(snapshot, changes, id) else { return require_glyphs(None, id, text).map(|()| id.to_owned()) };
    if let Some((style, _)) = fonts::embedding::embedded_characters(font) {
        let style = style.to_owned();
        let former = font.clone();
        return embed(snapshot, changes, &style, Some(former), text);
    }
    let codec = fonts.codec(id);
    if codec.is_some_and(|codec| lines(text).all(|line| codec.shows_text(line))) {
        map_unicode(fonts, changes, id, text);
        return Ok(id.to_owned());
    }
    let unembedded = match &font.kind {
        PdfFontKind::Type1 { program, .. } | PdfFontKind::TrueType { program, .. } => program.is_none(),
        _ => false,
    };
    let unordered = fonts::direction::is_directional(text) && codec.is_some_and(|codec| painted_characters(text).is_some_and(|painted| painted.iter().all(|character| codec.shows_run(character.encode_utf8(&mut [0; 4])))));
    if !unembedded && !unordered { return require_glyphs(codec, id, text).map(|()| id.to_owned()); }
    let style = fonts::embedding::embedded_style(font.base_font()).to_owned();
    embed(snapshot, changes, &style, None, text)
}

fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.split('\n').map(|line| line.strip_suffix('\r').unwrap_or(line))
}

/// 🖍️ The characters whose glyphs show `text`, or `None` when a joining letter has no presentation form.
fn painted_characters(text: &str) -> Option<Vec<char>> {
    let mut painted = Vec::new();
    for line in lines(text) {
        for character in fonts::direction::painted(line)? {
            if !painted.contains(&character) { painted.push(character); }
        }
    }
    Some(painted)
}

/// 🔀️ Whether a document font has every glyph of the right-to-left `text` and lacks only the direction marks that keep its order.
fn shown_out_of_order(snapshot: &PdfSnapshot, text: &str) -> bool {
    use fonts::direction::{is_directional, DirectionMarks, LineLayout, UnicodeLineLayout};
    let Some(glyphs) = lines(text).map(|line| UnicodeLineLayout.shown(line, DirectionMarks::Omitted)).collect::<Option<Vec<_>>>().filter(|_| is_directional(text)) else { return false };
    let mut fonts = FontMeasurements::new(snapshot);
    snapshot.fonts.iter().any(|font| fonts.codec(&font.id).is_some_and(|codec| glyphs.iter().flatten().all(|glyph| codec.shows_run(glyph.encode_utf8(&mut [0; 4])))))
}

fn staged_font<'a>(snapshot: &'a PdfSnapshot, changes: &'a [PdfMutation], id: &str) -> Option<&'a PdfFont> {
    changes.iter().rev().find_map(|change| match change { PdfMutation::SetFont(change) if change.font.id == id => Some(&change.font), _ => None }).or_else(|| snapshot.font(id))
}

/// 🆕️ The first font id that neither `snapshot` nor the staged `changes` use.
pub fn fresh_font(snapshot: &PdfSnapshot, changes: &[PdfMutation]) -> String {
    (1..).map(|index| format!("F{index}")).find(|id| staged_font(snapshot, changes, id).is_none()).expect("available PDF font id")
}

/// 🏷️ Completes the `ToUnicode` map of a composite document font for the right-to-left glyphs an edit newly shows, so readers copy the letters they stand for.
fn map_unicode(fonts: &mut FontMeasurements<'_>, changes: &mut Vec<PdfMutation>, id: &str, text: &str) {
    if !fonts::direction::is_directional(text) { return; }
    let missing: Vec<(u32, String)> = fonts.codec(id).map(|codec| lines(text).flat_map(|line| codec.unmapped_codes(line)).collect()).unwrap_or_default();
    if missing.is_empty() { return; }
    let Some(mut font) = staged_font(fonts.snapshot(), changes, id).cloned() else { return };
    let map = font.to_unicode.get_or_insert_with(|| PdfToUnicode { byte_width: 2, mappings: Vec::new() });
    for (code, text) in missing {
        let known = map.mappings.iter().any(|mapping| matches!(mapping, PdfToUnicodeMapping::Char { code: mapped, .. } if *mapped == code));
        if !known { map.mappings.push(PdfToUnicodeMapping::Char { code, text }); }
    }
    changes.retain(|change| !matches!(change, PdfMutation::SetFont(change) if change.font.id == id));
    changes.push(PdfMutation::SetFont(SetFont { font, index: None }));
}

/// 🧩️ Shows `text` with the embedded subset `former`, else with the document's subset of the same style, else with a new one, growing it as needed; when no bundled face has a character, with a document font that shows the whole text (an embedded font file), else refused.
fn embed(snapshot: &PdfSnapshot, changes: &mut Vec<PdfMutation>, style: &str, former: Option<PdfFont>, text: &str) -> Result<String, Fault> {
    let covered = |character: &char| fonts::direction::DIRECTION_MARKS.contains(character) || fonts::embedding::embedded_face_covers(*character);
    let Some(painted) = painted_characters(text).filter(|painted| painted.iter().all(covered)) else {
        let mut fonts = FontMeasurements::new(snapshot);
        if let Some(font) = snapshot.fonts.iter().find(|font| fonts.codec(&font.id).is_some_and(|codec| lines(text).all(|line| codec.shows_text(line)))) { return Ok(font.id.clone()); }
        if shown_out_of_order(snapshot, text) { return Err(refuse(PdfFault::MixedDirection, "the document font has no direction marks")); }
        let shows = |character: char| painted_characters(character.encode_utf8(&mut [0; 4])).is_some_and(|painted| painted.iter().all(covered));
        let character = lines(text).flat_map(str::chars).find(|character| !shows(*character)).unwrap_or(char::REPLACEMENT_CHARACTER);
        let kind = if fonts::embedding::is_arabic(character) { PdfFault::NoArabicFont } else { PdfFault::NoFontCovers };
        return Err(refuse_character(kind, "no available PDF font shows", character));
    };
    let ids: std::collections::BTreeSet<&str> = snapshot.fonts.iter().map(|font| font.id.as_str()).chain(changes.iter().filter_map(|change| match change { PdfMutation::SetFont(change) => Some(change.font.id.as_str()), _ => None })).collect();
    let former = former.or_else(|| ids.into_iter().filter_map(|id| staged_font(snapshot, changes, id)).find(|font| fonts::embedding::embedded_characters(font).is_some_and(|(known, _)| known == style)).cloned());
    let mut characters = former.as_ref().and_then(fonts::embedding::embedded_characters).map(|(_, characters)| characters).unwrap_or_default();
    let shown = characters.len();
    for character in painted {
        if !characters.contains(&character) { characters.push(character); }
    }
    if let Some(font) = former.as_ref().filter(|_| characters.len() == shown) { return Ok(font.id.clone()); }
    let id = former.as_ref().map_or_else(|| fresh_font(snapshot, changes), |font| font.id.clone());
    let subset = fonts::embedding::embed_subset(&id, style, &characters).ok_or_else(|| fault("the bundled PDF font cannot be subset"))?;
    let staged = |value: &PdfObject| former.as_ref().is_some_and(|font| fonts::embedding::is_staged_subset(value, Some(font)));
    let pending = changes.iter().position(|change| match change {
        PdfMutation::InsertObject(change) => staged(&change.value),
        PdfMutation::SetObjectValue(change) => staged(&change.value),
        _ => false,
    });
    match pending {
        Some(at) => match &mut changes[at] {
            PdfMutation::InsertObject(change) => change.value = subset.program,
            PdfMutation::SetObjectValue(change) => change.value = subset.program,
            _ => unreachable!("the position names a staging mutation"),
        },
        None => match snapshot.objects.iter().find(|object| staged(&object.value)) {
            Some(object) => changes.push(PdfMutation::SetObjectValue(SetObjectValue { id: object.id, value: subset.program, index: None, admitted_stream_roles: None })),
            None => {
                let inserted = changes.iter().filter_map(|change| match change { PdfMutation::InsertObject(change) => Some(change.id.num), _ => None });
                let number = snapshot.objects.iter().map(|object| object.id.num).chain(inserted).max().unwrap_or(0).checked_add(1).ok_or_else(|| fault("PDF object numbers are exhausted"))?;
                changes.push(PdfMutation::InsertObject(InsertObject { id: ObjRef { num: number, gen: 0 }, value: subset.program, index: None, admitted_stream_roles: None }));
            }
        },
    }
    changes.retain(|change| !matches!(change, PdfMutation::SetFont(change) if change.font.id == id));
    changes.push(PdfMutation::SetFont(SetFont { font: subset.font, index: None }));
    Ok(id)
}

fn refuse_shaping(text: &str) -> Result<(), Fault> {
    match text.chars().find(|character| fonts::embedding::needs_shaping(*character)) {
        Some(character) => Err(refuse_character(PdfFault::ScriptUnsupported, "text insertion cannot lay out", character)),
        None => Ok(()),
    }
}

fn refuse_character(kind: PdfFault, detail: &str, character: char) -> Fault {
    refuse(kind, format!("{detail} U+{:04X}", u32::from(character))).with_param("character", format!("{character} (U+{:04X})", u32::from(character)))
}

/// 🔡️ Refuses `text` the font cannot encode, naming the first such character; without a codec only printable ASCII is encodable.
fn require_glyphs(codec: Option<&fonts::FontCodec>, font: &str, text: &str) -> Result<(), Fault> {
    let shows = |part: &str| codec.map_or_else(|| part.bytes().all(|byte| (0x20..=0x7E).contains(&byte)), |codec| codec.shows_text(part));
    if shows(text) { return Ok(()); }
    let character = text.chars().find(|character| !shows(character.encode_utf8(&mut [0; 4]))).or_else(|| text.chars().next()).unwrap_or(char::REPLACEMENT_CHARACTER);
    Err(refuse(PdfFault::GlyphsMissing, format!("PDF font {font} cannot show U+{:04X}", u32::from(character)))
        .with_param("font", font.to_string())
        .with_param("character", format!("{character} (U+{:04X})", u32::from(character))))
}

pub fn new_standard_font(snapshot: &PdfSnapshot, base_font: &str) -> PdfFont {
    let occupied: std::collections::HashSet<_> = snapshot.fonts.iter().map(|font| font.id.as_str()).collect();
    let id = (1..).map(|index| format!("F{index}")).find(|id| !occupied.contains(id.as_str())).expect("available PDF font id");
    PdfFont::standard(id, base_font)
}

/// ✏️ Shows `text` instead of the run's text with font `name`, keeping the run's place, size and paint, and selects the run's own font again behind it. Leaves `content` intact on error.
pub fn replace_shown_text(content: &mut Vec<PdfOp>, object: &PageObject, text: &str, name: String) -> Result<(), Fault> {
    prepare_shown_text(object, text, |index| content.get(index))?.apply(content, object, name);
    Ok(())
}

/// 🪶️ A checked text show and the operators required to restore the following cursor.
pub struct PreparedTextReplacement {
    paint: PdfOp,
    restore: Vec<PdfOp>,
}

impl PreparedTextReplacement {
    /// 📦️ Emits the prepared operations for a single forward page assembly.
    pub fn into_operators(self, object: &PageObject, name: String) -> Vec<PdfOp> {
        if name != object.font { return styled_text_operators(object, self.paint, name, object.font_size, self.restore); }
        let mut operations = Vec::with_capacity(1 + self.restore.len());
        operations.push(self.paint);
        operations.extend(self.restore);
        operations
    }

    /// ✏️ Applies the prepared change to the same content and object it was read from.
    pub fn apply(self, content: &mut Vec<PdfOp>, object: &PageObject, name: String) {
        if name != object.font {
            apply_text_style(content, object, self.paint, name, object.font_size, self.restore);
        } else {
            content[object.end] = self.paint;
            content.splice(object.end + 1..object.end + 1, self.restore);
        }
    }
}

/// 🔤️ Prepares a text change without cloning the underlying page or changing its resources.
pub fn prepare_shown_text<'a>(object: &PageObject, text: &str, read: impl Fn(usize) -> Option<&'a PdfOp>) -> Result<PreparedTextReplacement, Fault> {
    let original = read(object.end).ok_or_else(|| fault("the text show operation is gone"))?;
    let restore = (object.end + 1..).map_while(read).find_map(cursor_boundary).unwrap_or(false);
    prepare_text_edit(original, object, text, restore)
}

fn prepare_text_edit(original: &PdfOp, object: &PageObject, text: &str, restore: bool) -> Result<PreparedTextReplacement, Fault> {
    let paint = showing(original, text)?;
    let restore = restore_cursor(object, restore)?;
    Ok(PreparedTextReplacement { paint, restore })
}

/// 🔍️ Prepares descending text edits with one reverse scan of the original page operators.
pub fn plan_page_replacements<'a>(content: impl DoubleEndedIterator<Item = &'a PdfOp> + ExactSizeIterator) -> impl FnMut(&PageObject, &str) -> Result<PreparedTextReplacement, Fault> {
    let mut operators = content.enumerate().rev().peekable();
    let mut restore = false;
    move |object, text| {
        while let Some((index, original)) = operators.next_if(|(index, _)| *index >= object.end) {
            let following = restore;
            restore = cursor_boundary(original).unwrap_or(restore);
            if index == object.end { return prepare_text_edit(original, object, text, following); }
        }
        Err(fault("text replacement indices must be unique and descending"))
    }
}

/// 📄️ Assembles a page once from its original operators and checked descending replacements.
pub fn apply_page_replacements<'a>(content: impl ExactSizeIterator<Item = &'a PdfOp>, mut edits: Vec<(usize, Vec<PdfOp>)>) -> Result<PdfContent, Fault> {
    let mut previous = content.len();
    let mut length = previous;
    for (index, replacement) in &edits {
        if *index >= previous || replacement.is_empty() { return Err(fault("invalid text replacement plan")); }
        previous = *index;
        length = length.checked_add(replacement.len() - 1).ok_or_else(|| fault("the replaced page is too large"))?;
    }
    if length > PDF_CONTENT_MAXIMUM_OPERATORS { return Err(fault("the replaced page is too large")); }
    let mut result = PdfContent::default();
    let mut append = |op| result.try_push(op).map_err(|error| fault(error.reason));
    for (index, original) in content.enumerate() {
        if edits.last().is_some_and(|(target, _)| *target == index) {
            for op in edits.pop().expect("validated descending replacement").1 { append(op)?; }
        } else {
            append(original.clone())?;
        }
    }
    Ok(result)
}

/// 🖊️ The show operator `op` with `text` as its whole line; a right-to-left line leaves its positioned array, whose items are painted one by one.
pub fn showing(op: &PdfOp, text: &str) -> Result<PdfOp, Fault> {
    let mut op = op.clone();
    match &mut op {
        PdfOp::ShowText { text: shown } | PdfOp::NextLineShowText { text: shown } | PdfOp::NextLineShowTextSpaced { text: shown, .. } => *shown = PdfTextString::text(text),
        PdfOp::ShowTextArray { .. } if fonts::direction::is_directional(text) => op = PdfOp::ShowText { text: PdfTextString::text(text) },
        PdfOp::ShowTextArray { items } => *items = vec![PdfTextArrayItem::Text { text: text.to_owned() }],
        _ => return Err(fault("selected object has no text show operation")),
    }
    Ok(op)
}

pub fn text_cursor_after(content: &[PdfOp], object: &PageObject) -> Result<Vec<PdfOp>, Fault> {
    restore_cursor(object, content[object.end + 1..].iter().find_map(cursor_boundary).unwrap_or(false))
}

fn cursor_boundary(op: &PdfOp) -> Option<bool> {
    match op {
        PdfOp::EndText | PdfOp::BeginText | PdfOp::SetTextMatrix { .. } | PdfOp::NextLine | PdfOp::MoveText { .. } | PdfOp::NextLineShowText { .. } | PdfOp::NextLineShowTextSpaced { .. } => Some(false),
        PdfOp::ShowText { .. } | PdfOp::ShowTextArray { .. } => Some(true),
        _ => None,
    }
}

fn restore_cursor(object: &PageObject, required: bool) -> Result<Vec<PdfOp>, Fault> {
    if !required { return Ok(Vec::new()); }
    let placement = object.text_placement.as_ref().ok_or_else(|| fault("text placement is missing"))?;
    let inverse = invert(placement.line).ok_or_else(|| fault("cannot restore a singular text line matrix"))?;
    let (advance, _) = apply(inverse, placement.next_origin.0, placement.next_origin.1);
    let mut restore = vec![PdfOp::SetTextMatrix { matrix: placement.line }];
    append_advance(&mut restore, advance, object.font_size, placement.horizontal_scale)?;
    Ok(restore)
}

pub fn delete_paint(content: &mut Vec<PdfOp>, object: &PageObject) {
    let span = object.start..=object.end;
    match object.kind {
        ObjectKind::Vector => {
            if content[span.clone()].iter().any(|op| matches!(op, PdfOp::Clip | PdfOp::ClipEvenOdd)) {
                content[object.end] = PdfOp::EndPath;
                return;
            }
            content.remove(object.end);
            content.extract_if(object.start..object.end, |op| matches!(op,
                PdfOp::MoveTo { .. } | PdfOp::LineTo { .. } | PdfOp::Rectangle { .. } | PdfOp::ClosePath |
                PdfOp::CurveTo { .. } | PdfOp::CurveToInitial { .. } | PdfOp::CurveToFinal { .. }
            )).for_each(drop);
        }
        ObjectKind::Image | ObjectKind::Form | ObjectKind::Text | ObjectKind::Shading => { content.remove(object.end); }
        ObjectKind::Annotation => unreachable!("annotations use page mutations"),
    }
}

pub fn translate_object(content: &mut Vec<PdfOp>, object: &PageObject, dx: f64, dy: f64) -> Result<(), Fault> {
    match object.kind {
        ObjectKind::Text => return translate_text(content, object, dx, dy),
        ObjectKind::Image | ObjectKind::Form => return transform_xobject(content, object, [1.0, 0.0, 0.0, 1.0, dx, dy]),
        ObjectKind::Vector => return transform_path(content, object, [1.0, 0.0, 0.0, 1.0, dx, dy]),
        ObjectKind::Shading | ObjectKind::Annotation => {}
    }
    Ok(())
}

pub fn resize_object(content: &mut Vec<PdfOp>, object: &PageObject, x: f64, y: f64, width: f64, height: f64) -> Result<(), Fault> {
    match object.kind {
        ObjectKind::Vector | ObjectKind::Image | ObjectKind::Form => {
            let sx = if object.width == 0.0 { 1.0 } else { width / object.width };
            let sy = if object.height == 0.0 { 1.0 } else { height / object.height };
            let transform = [sx, 0.0, 0.0, sy, x - object.x * sx, y - object.y * sy];
            return if object.kind == ObjectKind::Vector {
                transform_path(content, object, transform)
            } else {
                transform_xobject(content, object, transform)
            };
        }
        ObjectKind::Text => return resize_text(content, object, x, y, width, height),
        ObjectKind::Shading | ObjectKind::Annotation => {}
    }
    Ok(())
}

/// 🎨️ The operators that restore the colour in force after `content`.
pub fn previous_color(content: &[PdfOp], stroking: bool) -> Vec<PdfOp> {
    use PdfOp::*;
    let mut nested = 0;
    let mut components = None;
    for op in content.iter().rev() {
        match (stroking, op) {
            (_, Restore) => nested += 1,
            (_, Save) if nested > 0 => nested -= 1,
            _ if nested > 0 => {}
            (true, SetStrokeColor { .. } | SetStrokeColorN { .. }) |
            (false, SetFillColor { .. } | SetFillColorN { .. }) if components.is_none() => components = Some(op.clone()),
            (true, SetStrokeGray { .. } | SetStrokeRgb { .. } | SetStrokeCmyk { .. } | SetStrokeColorSpace { .. }) |
            (false, SetFillGray { .. } | SetFillRgb { .. } | SetFillCmyk { .. } | SetFillColorSpace { .. }) => {
                return std::iter::once(op.clone()).chain(components).collect();
            }
            _ => {}
        }
    }
    let initial = if stroking { SetStrokeGray { gray: 0.0 } } else { SetFillGray { gray: 0.0 } };
    std::iter::once(initial).chain(components).collect()
}

pub fn set_fill(content: &mut Vec<PdfOp>, object: &PageObject, red: f64, green: f64, blue: f64) {
    let at = object.end;
    let restore = previous_color(&content[..at], false);
    match content[at] {
        PdfOp::Stroke => content[at] = PdfOp::FillStroke,
        PdfOp::CloseStroke => content[at] = PdfOp::CloseFillStroke,
        _ => {}
    }
    content.splice(at + 1..at + 1, restore);
    content.insert(at, PdfOp::SetFillRgb { r: red, g: green, b: blue });
}

pub fn set_stroke(content: &mut Vec<PdfOp>, object: &PageObject, red: f64, green: f64, blue: f64, width: f64) {
    if let Some(op) = content.get_mut(object.end) {
        match op {
            PdfOp::Fill => *op = PdfOp::FillStroke,
            PdfOp::FillEvenOdd => *op = PdfOp::FillStrokeEvenOdd,
            _ => {}
        }
    }
    let at = object.end;
    let mut restore = previous_color(&content[..at], true);
    restore.push(PdfOp::SetLineWidth { width: object.line_width });
    content.splice(at + 1..at + 1, restore);
    content.splice(at..at, [PdfOp::SetStrokeRgb { r: red, g: green, b: blue }, PdfOp::SetLineWidth { width: width.max(0.0) }]);
}

fn translate_text(content: &mut Vec<PdfOp>, object: &PageObject, dx: f64, dy: f64) -> Result<(), Fault> {
    if dx == 0.0 && dy == 0.0 { return Ok(()); }
    let placement = object.text_placement.as_ref().ok_or_else(|| fault("text placement is missing"))?;
    let inverse = invert(object.text_transform).ok_or_else(|| fault("cannot move text drawn with a singular matrix"))?;
    let horizontal = inverse[0] * dx + inverse[2] * dy;
    let vertical = inverse[1] * dx + inverse[3] * dy;
    if horizontal != 0.0 && object.font_size == 0.0 { return Err(fault("cannot shift text with zero font size")); }
    let adjust = |amount| PdfOp::ShowTextArray { items: vec![PdfTextArrayItem::Adjust { amount }] };
    let mut replacement = Vec::new();
    let paint = show_with_explicit_line(content[object.end].clone(), &mut replacement);
    if vertical != 0.0 { replacement.push(PdfOp::SetTextRise { rise: placement.rise + vertical }); }
    if horizontal != 0.0 { replacement.push(adjust(-horizontal * 1000.0 / object.font_size)); }
    replacement.push(paint);
    if horizontal != 0.0 { replacement.push(adjust(horizontal * 1000.0 / object.font_size)); }
    if vertical != 0.0 { replacement.push(PdfOp::SetTextRise { rise: placement.rise }); }
    content.splice(object.end..=object.end, replacement);
    Ok(())
}

/// ↩️ Splits a combined line-advancing show operator into the state operators, pushed onto `replacement`, and the plain show.
pub fn show_with_explicit_line(op: PdfOp, replacement: &mut Vec<PdfOp>) -> PdfOp {
    match op {
        PdfOp::NextLineShowText { text } => {
            replacement.push(PdfOp::NextLine);
            PdfOp::ShowText { text }
        }
        PdfOp::NextLineShowTextSpaced { word_spacing, char_spacing, text } => {
            replacement.extend([PdfOp::SetWordSpacing { spacing: word_spacing }, PdfOp::SetCharSpacing { spacing: char_spacing }, PdfOp::NextLine]);
            PdfOp::ShowText { text }
        }
        op => op,
    }
}

pub fn restyle_text(content: &mut Vec<PdfOp>, object: &PageObject, paint: PdfOp, name: String, size: f64) -> Result<(), Fault> {
    let restore = text_cursor_after(content, object)?;
    apply_text_style(content, object, paint, name, size, restore);
    Ok(())
}

fn apply_text_style(content: &mut Vec<PdfOp>, object: &PageObject, paint: PdfOp, name: String, size: f64, restore: Vec<PdfOp>) {
    content.splice(object.end..=object.end, styled_text_operators(object, paint, name, size, restore));
}

fn styled_text_operators(object: &PageObject, paint: PdfOp, name: String, size: f64, restore: Vec<PdfOp>) -> Vec<PdfOp> {
    let mut replacement = Vec::new();
    let paint = show_with_explicit_line(paint, &mut replacement);
    replacement.extend([PdfOp::SetFont { name, size }, paint]);
    if !object.font.is_empty() { replacement.push(PdfOp::SetFont { name: object.font.clone(), size: object.font_size }); }
    replacement.extend(restore);
    replacement
}

pub fn delete_text(content: &mut Vec<PdfOp>, object: &PageObject) -> Result<(), Fault> {
    let placement = object.text_placement.as_ref().ok_or_else(|| fault("text placement is missing"))?;
    let inverse = invert(placement.matrix).ok_or_else(|| fault("cannot restore a singular text matrix"))?;
    let (advance, _) = apply(inverse, placement.next_origin.0, placement.next_origin.1);
    let mut replacement = Vec::new();
    show_with_explicit_line(content[object.end].clone(), &mut replacement);
    append_advance(&mut replacement, advance, object.font_size, placement.horizontal_scale)?;
    content.splice(object.end..=object.end, replacement);
    Ok(())
}

fn resize_text(content: &mut Vec<PdfOp>, object: &PageObject, x: f64, y: f64, width: f64, height: f64) -> Result<(), Fault> {
    let placement = object.text_placement.as_ref().ok_or_else(|| fault("text placement is missing"))?;
    if object.width <= 0.0 || object.height <= 0.0 || object.font_size * placement.horizontal_scale == 0.0 {
        return Err(fault("cannot resize text without an advance and height"));
    }
    let sx = width / object.width;
    let sy = height / object.height;
    let world = [sx, 0.0, 0.0, sy, x - sx * object.x, y - sy * object.y];
    let inverse = invert(object.ctm).ok_or_else(|| fault("cannot resize text drawn with a singular matrix"))?;
    let matrix = multiply(inverse, multiply(world, multiply(object.ctm, placement.matrix)));
    let line_inverse = invert(placement.line).ok_or_else(|| fault("cannot restore a singular text line matrix"))?;
    let (advance, _) = apply(line_inverse, placement.next_origin.0, placement.next_origin.1);
    let mut replacement = Vec::new();
    let paint = show_with_explicit_line(content[object.end].clone(), &mut replacement);
    replacement.extend([PdfOp::SetTextMatrix { matrix }, paint, PdfOp::SetTextMatrix { matrix: placement.line }]);
    append_advance(&mut replacement, advance, object.font_size, placement.horizontal_scale)?;
    content.splice(object.end..=object.end, replacement);
    Ok(())
}

fn transform_xobject(content: &mut Vec<PdfOp>, object: &PageObject, transform: PdfMatrix) -> Result<(), Fault> {
    let inverse = invert(object.ctm).ok_or_else(|| fault("cannot transform an object drawn with a singular matrix"))?;
    let matrix = multiply(inverse, multiply(transform, object.ctm));
    let at = object.end;
    content.insert(at + 1, PdfOp::Restore);
    content.splice(at..at, [PdfOp::Save, PdfOp::Transform { matrix }]);
    Ok(())
}

fn advance_ctm(stack: &mut Vec<PdfMatrix>, op: &PdfOp) {
    match op {
        PdfOp::Save => stack.push(*stack.last().unwrap()),
        PdfOp::Restore if stack.len() > 1 => { stack.pop(); }
        PdfOp::Transform { matrix } => {
            let current = stack.last_mut().unwrap();
            *current = multiply(*current, *matrix);
        }
        _ => {}
    }
}

fn transform_path(content: &mut Vec<PdfOp>, object: &PageObject, transform: PdfMatrix) -> Result<(), Fault> {
    let mut stack = vec![PDF_IDENTITY_MATRIX];
    for op in &content[..object.start] {
        advance_ctm(&mut stack, op);
    }
    let mut replacement = Vec::new();
    for mut op in content[object.start..object.end].iter().cloned() {
        advance_ctm(&mut stack, &op);
        if !matches!(op, PdfOp::MoveTo { .. } | PdfOp::LineTo { .. } | PdfOp::CurveTo { .. } |
            PdfOp::CurveToInitial { .. } | PdfOp::CurveToFinal { .. } | PdfOp::Rectangle { .. }) {
            replacement.push(op);
            continue;
        }
        let ctm = *stack.last().unwrap();
        let inverse = invert(ctm).ok_or_else(|| fault("cannot transform a path drawn with a singular matrix"))?;
        let local = multiply(inverse, multiply(transform, ctm));
        let point = |x: &mut f64, y: &mut f64| { (*x, *y) = apply(local, *x, *y); };
        match &mut op {
            PdfOp::MoveTo { x, y } | PdfOp::LineTo { x, y } => point(x, y),
            PdfOp::CurveTo { x1, y1, x2, y2, x3, y3 } => { point(x1, y1); point(x2, y2); point(x3, y3); }
            PdfOp::CurveToInitial { x2, y2, x3, y3 } => { point(x2, y2); point(x3, y3); }
            PdfOp::CurveToFinal { x1, y1, x3, y3 } => { point(x1, y1); point(x3, y3); }
            PdfOp::Rectangle { x, y, width, height } => {
                let (left, bottom) = apply(local, *x, *y);
                if local[1] == 0.0 && local[2] == 0.0 {
                    (*x, *y) = (left, bottom);
                    *width *= local[0];
                    *height *= local[3];
                } else {
                    replacement.push(PdfOp::MoveTo { x: left, y: bottom });
                    for (px, py) in [(*x + *width, *y), (*x + *width, *y + *height), (*x, *y + *height)] {
                        let (x, y) = apply(local, px, py);
                        replacement.push(PdfOp::LineTo { x, y });
                    }
                    replacement.push(PdfOp::ClosePath);
                    continue;
                }
            }
            _ => unreachable!(),
        }
        replacement.push(op);
    }
    content.splice(object.start..object.end, replacement);
    Ok(())
}
//#endregion 🧮️ContentOps
