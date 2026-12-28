//! 🗂️ The fonts a drawing carries: the asset, a text's reference to one, the searchable font list, the stand-in for a
//! missing font and the stepped intake of a font file. A text keeps `font_family` as the bundled face that stands in, so a
//! missing font is shown by name and never replaced.
use semio_framework_2d_text_font::identity::{FontEmbedding, FontIdentity, FontOutlines};
use semio_framework_2d_text_font::library::{admit_font, choose_face, font_families, FontMessage};
use semio_framework_value::paged::PagedUtf8;

/// 🔤️ One carried font face: its identity and the byte file that holds it.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
pub struct DrawingFontAsset {
    pub family: PagedUtf8<{ usize::MAX }>,
    pub style: PagedUtf8<{ usize::MAX }>,
    pub weight: u16,
    pub italic: bool,
    pub root: PagedUtf8<{ usize::MAX }>,
    pub byte_size: u64,
}

impl DrawingFontAsset {
    /// 🗃️ The byte file the operation names, `None` for a malformed root or size.
    pub fn reference(&self) -> Option<protocol::ByteReference> {
        protocol::ByteReference::from_root_hex(&self.root.to_string_owner(), self.byte_size)
    }
}

/// 🔤️ The carried family a text asks for.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
pub struct DrawingTextFont {
    pub family: PagedUtf8<{ usize::MAX }>,
}

impl DrawingTextFont {
    /// ✅️ Whether the reference names a family of admitted length.
    pub fn valid(&self) -> bool {
        (1..=512).contains(&self.family.len())
    }
}

/// 📇️ One row of the font list: a bundled family, a carried family or a missing one a text still names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontEntry {
    pub family: String,
    pub bundled: Option<String>,
    pub weights: Vec<u16>,
    pub italic: bool,
    pub missing: bool,
}

/// 🔎️ A carried face as the resolver reads it: asset id, family, weight, italic.
pub type CarriedFace<'a> = (&'a str, &'a str, u16, bool);

fn identity((_, family, weight, italic): &CarriedFace<'_>) -> FontIdentity {
    FontIdentity { family: (*family).to_string(), style: style_name(*weight, *italic), weight: *weight, italic: *italic, outlines: FontOutlines::TrueType, embedding: FontEmbedding::Installable, glyphs: 1 }
}

fn style_name(weight: u16, italic: bool) -> String {
    format!("{weight}{}", if italic { " italic" } else { "" })
}

/// 📇️ Bundled families first, then carried ones by name, then the families texts name that nothing carries. `bundled` is
/// `(reference, name, has italic)`; `query` keeps the rows whose name contains it, ignoring case.
pub fn font_entries(bundled: &[(&str, &str, bool)], carried: &[CarriedFace<'_>], named: &[&str], query: &str) -> Vec<FontEntry> {
    let faces = carried.iter().map(identity).collect::<Vec<_>>();
    let mut entries = bundled.iter().map(|(reference, name, italic)| FontEntry { family: (*name).to_string(), bundled: Some((*reference).to_string()), weights: vec![400], italic: *italic, missing: false }).collect::<Vec<_>>();
    for family in font_families(&faces) {
        let mut weights = family.faces.iter().map(|face| face.weight).collect::<Vec<_>>();
        weights.dedup();
        entries.push(FontEntry { italic: family.faces.iter().any(|face| face.italic), family: family.name, bundled: None, weights, missing: false });
    }
    let mut absent = named.iter().filter(|name| !carried.iter().any(|face| face.1 == **name)).collect::<Vec<_>>();
    absent.sort();
    absent.dedup();
    entries.extend(absent.into_iter().map(|name| FontEntry { family: (*name).to_string(), bundled: None, weights: Vec::new(), italic: false, missing: true }));
    let query = query.trim().to_lowercase();
    entries.retain(|entry| entry.family.to_lowercase().contains(&query));
    entries
}

/// 🔁️ What a text is set with: a carried asset, or `None` for its bundled fallback, and what to tell the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedFont {
    pub asset: Option<String>,
    pub notice: Option<FontMessage>,
}

/// 🔎️ Resolves a text's carried family at the text's weight and slant; `fallback` is the name of its bundled family.
pub fn resolve_text_font(font: Option<&DrawingTextFont>, weight: u16, italic: bool, fallback: &str, carried: &[CarriedFace<'_>]) -> ResolvedFont {
    let Some(font) = font else { return ResolvedFont { asset: None, notice: None } };
    let family = font.family.to_string_owner();
    let faces = carried.iter().map(identity).collect::<Vec<_>>();
    match choose_face(&font_families(&faces), &family, weight, italic, "") {
        Some(choice) => ResolvedFont { asset: carried.get(choice.face).map(|face| face.0.to_string()), notice: choice.notice },
        None => ResolvedFont { asset: None, notice: Some(FontMessage {
            en: format!("The font {family} is missing; showing {fallback} instead. The text keeps {family} until you choose another font."),
            de: format!("Die Schrift {family} fehlt; stattdessen wird {fallback} angezeigt. Der Text behält {family}, bis du eine andere Schrift wählst."),
        }) },
    }
}

/// ⏳️ One font file on its way into a drawing: admitted first, then fed to the byte tree one chunk per step. Dropping it
/// cancels.
pub struct FontIntake {
    identity: FontIdentity,
    tree: protocol::ByteTreeJob,
    taken: usize,
}

impl FontIntake {
    /// 🛂️ Admits `bytes` against the faces and bytes the drawing already carries.
    pub fn new(bytes: &[u8], held: &[FontIdentity], held_bytes: usize) -> Result<Self, &'static str> {
        let identity = admit_font(bytes, held, held_bytes)?;
        let tree = protocol::ByteTreeJob::new(bytes.len() as u64).map_err(|_| "font.too-large")?;
        Ok(Self { identity, tree, taken: 0 })
    }

    /// 📏️ Bytes done so far.
    pub fn progress(&self) -> usize {
        self.taken
    }

    /// 👣️ Takes the next chunk of `bytes` and answers its address and range, for the caller to store; `None` when done.
    pub fn step(&mut self, bytes: &[u8]) -> Result<Option<([u8; 32], std::ops::Range<usize>)>, &'static str> {
        let Some(length) = self.tree.next_length() else { return Ok(None) };
        let range = self.taken..self.taken + length;
        let address = self.tree.push(bytes.get(range.clone()).ok_or("font.truncated")?).map_err(|_| "font.truncated")?;
        self.taken = range.end;
        Ok(Some((address, range)))
    }

    /// 🏁️ The asset and the root blob to store under its root.
    pub fn finish(self) -> Result<(DrawingFontAsset, Vec<u8>), &'static str> {
        let (file, root) = self.tree.finish().map_err(|_| "font.truncated")?;
        Ok((DrawingFontAsset { family: self.identity.family.as_str().into(), style: self.identity.style.as_str().into(), weight: self.identity.weight, italic: self.identity.italic, root: file.root_hex().as_str().into(), byte_size: file.byte_size }, root))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
