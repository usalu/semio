extern crate self as semio_s_artifact_layout_layout_engine;
pub mod scene { pub mod text_fonts { pub use crate::face::LAYOUT_SANS_FACE; } }

fn main() -> std::io::Result<()> {
    use std::{fs, path::PathBuf};
    let out = PathBuf::from(std::env::args_os().nth(1).expect("fixture output folder"));
    fs::create_dir_all(&out)?;
    let face = &face::LAYOUT_SANS_FACE;
    fs::write(out.join("font.ttf"), face.bytes)?;
    fs::write(out.join("font-name.txt"), face.postscript_name)?;
    fs::write(out.join("descriptor.txt"), font_descriptor::SemanticFontDescriptor.to_string())?;
    fs::write(out.join("encoding.txt"), unicode::PDF_ENCODING_CMAP)?;
    fs::write(out.join("cid-widths.txt"), unicode::PDF_SEMANTIC_CID_WIDTHS)?;
    let marks: String = (0..=0x0370).filter_map(char::from_u32)
        .map(|scalar| if unicode::semantic_scalar_advances(scalar) { '1' } else { '0' }).collect();
    fs::write(out.join("advances.txt"), marks)?;

    let mut cmap = unicode::PDF_UNICODE_PREFIX.to_owned();
    for at in 0.. {
        let Some(range) = unicode::unicode_range(at) else { break; };
        use std::fmt::Write;
        write!(&mut cmap, "{range}").unwrap();
    }
    cmap.push_str(unicode::PDF_UNICODE_SUFFIX);
    fs::write(out.join("to-unicode.txt"), cmap)?;
    let family: String = "Layout Sans".chars().map(|scalar| semantic_text::font_family_scalar(scalar).to_string()).collect();
    fs::write(out.join("text-prefix.txt"), format!("{}{family}{}", semantic_text::PDF_LAYOUT_TEXT_PREFIX, semantic_text::text_properties(400, false)))?;
    fs::write(out.join("text-suffix.txt"), semantic_text::PDF_LAYOUT_TEXT_SUFFIX)?;
    Ok(())
}
