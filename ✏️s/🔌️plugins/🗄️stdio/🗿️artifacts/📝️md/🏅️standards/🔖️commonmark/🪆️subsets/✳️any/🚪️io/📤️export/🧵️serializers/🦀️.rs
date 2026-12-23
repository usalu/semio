//! 🧵️ CommonMark (md) export — a real, from-scratch block/inline renderer covering
//! https://spec.commonmark.org/'s common real-world subset. `MdSnapshot.blocks` is the complete
//! typed persisted source of truth (see the snapshot module's own doc comment for the exact
//! honest-subset scope and the deviations it lists); `render_markdown_blocks` is the codec's
//! write half, independently testable.

use crate::schema::snapshot::{MdBlock, MdInline};
use crate::standards::v_commonmark::subsets::any::io::import::deserializers::{parse_inline, parse_markdown_blocks};

//#region 🔖️BlockRenderer
/// 📤 Top-level entry: renders the complete block sequence back to CommonMark text. Documented
/// normal form (see the snapshot module's doc comment): indented code re-emits fenced, list
/// tightness/marker style is normalized, and no attempt is made at byte-identical round-trip --
/// `decode(encode(x)) == x` at the SNAPSHOT level (semantic fixed point) is the contract, not
/// byte preservation of arbitrary source text (`codec_retention_law`).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn render_markdown_blocks(blocks: &[MdBlock]) -> String {
    let mut out = String::new();
    render_blocks(blocks, &mut out);
    while out.ends_with('\n') {
        out.pop();
    }
    out
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn render_blocks(blocks: &[MdBlock], out: &mut String) {
    for block in blocks {
        render_block(block, out);
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn render_block(block: &MdBlock, out: &mut String) {
    match block {
        MdBlock::Heading { level, inlines } => {
            out.push_str(&"#".repeat((*level).clamp(1, 6) as usize));
            out.push(' ');
            out.push_str(&render_inlines(inlines));
            out.push_str("\n\n");
        }
        MdBlock::Paragraph { inlines } => {
            out.push_str(&escape_line_starts(&render_inlines(inlines)));
            out.push_str("\n\n");
        }
        MdBlock::CodeBlock { info, literal } => {
            let longest = literal.lines().map(|line| line.trim_start().chars().take_while(|&c| c == '`').count()).max().unwrap_or(0);
            let fence = "`".repeat((longest + 1).max(3));
            out.push_str(&fence);
            if let Some(i) = info {
                out.push_str(i);
            }
            out.push('\n');
            out.push_str(literal);
            if !literal.is_empty() && !literal.ends_with('\n') {
                out.push('\n');
            }
            out.push_str(&fence);
            out.push_str("\n\n");
        }
        MdBlock::BlockQuote { blocks } => {
            let mut inner = String::new();
            render_blocks(blocks, &mut inner);
            while inner.ends_with('\n') {
                inner.pop();
            }
            for line in inner.lines() {
                out.push_str("> ");
                out.push_str(line);
                out.push('\n');
            }
            out.push('\n');
        }
        MdBlock::ThematicBreak => out.push_str("---\n\n"),
        MdBlock::HtmlBlock { raw } => {
            out.push_str(raw);
            out.push_str("\n\n");
        }
        MdBlock::List { ordered, start, tight, items } => {
            for (n, item) in (start.unwrap_or(1)..).zip(items.iter()) {
                let marker = if *ordered { format!("{n}. ") } else { "- ".to_string() };
                render_list_item(&marker, item, *tight, out);
            }
            if !items.is_empty() && !out.ends_with("\n\n") {
                out.push('\n');
            }
        }
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn render_list_item(marker: &str, blocks: &[MdBlock], tight: bool, out: &mut String) {
    let indent = " ".repeat(marker.chars().count());
    let mut first_line = true;
    for block in blocks {
        let mut buf = String::new();
        render_block(block, &mut buf);
        while buf.ends_with('\n') {
            buf.pop();
        }
        for line in buf.lines() {
            if first_line {
                out.push_str(marker);
            } else {
                out.push_str(&indent);
            }
            out.push_str(line);
            out.push('\n');
            first_line = false;
        }
    }
    if !tight {
        out.push('\n');
    }
}
//#endregion 🔖️BlockRenderer

//#region 🔖️InlineRenderer
/// 🛡️ Backslash-escapes `text` only when it would otherwise read back as markup.
fn escape_text(text: &str) -> String {
    if parse_inline(text) == [MdInline::Text { text: text.to_string() }] {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        if matches!(character, '\\' | '`' | '*' | '_' | '[' | ']' | '<') {
            out.push('\\');
        }
        out.push(character);
    }
    out
}

/// 🚧️ Escapes paragraph lines that would otherwise open a heading, quote, list, break or code fence.
fn escape_line_starts(text: &str) -> String {
    text.split('\n').map(|line| {
        if matches!(parse_markdown_blocks(line).first(), None | Some(MdBlock::Paragraph { .. } | MdBlock::HtmlBlock { .. })) {
            return line.to_string();
        }
        let digits = line.chars().take_while(char::is_ascii_digit).count();
        if line.chars().nth(digits).is_some_and(|character| character.is_ascii_punctuation()) {
            format!("{}\\{}", &line[..digits], &line[digits..])
        } else {
            line.to_string()
        }
    }).collect::<Vec<_>>().join("\n")
}

/// 🧮️ A GFM table source: the first row is the header; pipes inside cells are escaped.
pub fn render_gfm_table(rows: &[Vec<Vec<MdInline>>]) -> String {
    let width = rows.iter().map(Vec::len).max().unwrap_or(0).max(1);
    let line = |cells: Vec<String>| format!("| {} |", cells.join(" | "));
    let row = |cells: &[Vec<MdInline>]| line((0..width).map(|column| cells.get(column).map(|inlines| render_inlines(inlines).replace('|', "\\|").replace('\n', " ")).unwrap_or_default()).collect());
    let mut lines = vec![row(rows.first().map_or(&[][..], Vec::as_slice)), line(vec!["---".to_string(); width])];
    lines.extend(rows.iter().skip(1).map(|cells| row(cells)));
    lines.join("\n")
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn render_inlines(inlines: &[MdInline]) -> String {
    let mut out = String::new();
    for inline in inlines {
        render_inline(inline, &mut out);
    }
    out
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn render_inline(inline: &MdInline, out: &mut String) {
    match inline {
        MdInline::Text { text } => out.push_str(&escape_text(text)),
        MdInline::Emphasis { inlines } => {
            out.push('*');
            out.push_str(&render_inlines(inlines));
            out.push('*');
        }
        MdInline::Strong { inlines } => {
            out.push_str("**");
            out.push_str(&render_inlines(inlines));
            out.push_str("**");
        }
        MdInline::Code { literal } => {
            out.push('`');
            out.push_str(literal);
            out.push('`');
        }
        MdInline::Link { text, url, title } => {
            out.push('[');
            out.push_str(&render_inlines(text));
            out.push_str("](");
            out.push_str(url);
            if let Some(t) = title {
                out.push_str(" \"");
                out.push_str(t);
                out.push('"');
            }
            out.push(')');
        }
        MdInline::Image { alt, url, title } => {
            out.push_str("![");
            out.push_str(alt);
            out.push_str("](");
            out.push_str(url);
            if let Some(t) = title {
                out.push_str(" \"");
                out.push_str(t);
                out.push('"');
            }
            out.push(')');
        }
        MdInline::SoftBreak => out.push('\n'),
        MdInline::HardBreak => out.push_str("  \n"),
        MdInline::HtmlInline { raw } => out.push_str(raw),
    }
}
//#endregion 🔖️InlineRenderer
