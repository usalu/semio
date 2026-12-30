//! ⚠️ Typed refusals and notices, in English and German.

/// 🌐️ The language of a message; callers choose, none is assumed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PsdLanguage {
    En,
    De,
}

/// 🚫️ Why a document is not read or written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PsdError {
    NotPsd,
    UnsupportedVersion(u16),
    UnsupportedColorMode(u16),
    UnsupportedDepth(u16),
    UnsupportedCompression(u16),
    Truncated(&'static str),
    Malformed(&'static str),
    IncompleteCmykLayer,
    Limit { what: &'static str, requested: u64, limit: u64 },
    Cancelled,
}

impl PsdError {
    /// 🏷️ The stable code.
    pub const fn code(&self) -> &'static str {
        match self {
            Self::NotPsd => "psd.not-psd",
            Self::UnsupportedVersion(_) => "psd.unsupported.version",
            Self::UnsupportedColorMode(_) => "psd.unsupported.color-mode",
            Self::UnsupportedDepth(_) => "psd.unsupported.depth",
            Self::UnsupportedCompression(_) => "psd.unsupported.compression",
            Self::Truncated(_) => "psd.truncated",
            Self::Malformed(_) => "psd.malformed",
            Self::IncompleteCmykLayer => "psd.malformed.cmyk-layer-plates",
            Self::Limit { .. } => "psd.limit",
            Self::Cancelled => "psd.cancelled",
        }
    }

    /// 💬️ The sentence in `language`.
    pub fn message(&self, language: PsdLanguage) -> String {
        let pick = |en: String, de: String| if language == PsdLanguage::En { en } else { de };
        match self {
            Self::NotPsd => pick("This is not a Photoshop document.".into(), "Dies ist kein Photoshop-Dokument.".into()),
            Self::UnsupportedVersion(version) => pick(format!("Format version {version} is not supported."), format!("Die Formatversion {version} wird nicht unterstützt.")),
            Self::UnsupportedColorMode(mode) => {
                let name = match mode {
                    0 => "Bitmap",
                    7 => "Multichannel",
                    8 => "Duotone",
                    9 => "Lab",
                    _ => "?",
                };
                pick(format!("Colour mode {name} ({mode}) is not supported; convert the image to RGB or greyscale."), format!("Der Farbmodus {name} ({mode}) wird nicht unterstützt; das Bild in RGB oder Graustufen umwandeln."))
            }
            Self::UnsupportedDepth(depth) => pick(format!("{depth} bits per channel are not supported; use 8 or 16."), format!("{depth} Bit je Kanal werden nicht unterstützt; 8 oder 16 verwenden.")),
            Self::UnsupportedCompression(method) => pick(format!("Compression method {method} is not supported."), format!("Das Kompressionsverfahren {method} wird nicht unterstützt.")),
            Self::Truncated(context) => pick(format!("The file ends inside {context}."), format!("Die Datei endet innerhalb von {context}.")),
            Self::Malformed(context) => pick(format!("The file is damaged in {context}."), format!("Die Datei ist in {context} beschädigt.")),
            Self::IncompleteCmykLayer => pick(
                "A layer is missing one or more CMYK colour channels.".into(),
                "In einer Ebene fehlen ein oder mehrere CMYK-Farbkanäle.".into(),
            ),
            Self::Limit { what, requested, limit } => pick(format!("Too large: {what} is {requested}, the limit is {limit}."), format!("Zu groß: {what} ist {requested}, die Grenze ist {limit}.")),
            Self::Cancelled => pick("Cancelled.".into(), "Abgebrochen.".into()),
        }
    }
}

impl std::fmt::Display for PsdError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for PsdError {}

/// 🗒️ Stable code, English and German sentence of each notice.
pub const PSD_NOTICES: [(&str, &str, &str); 6] = [
    ("psd.read.cmyk-converted", "CMYK was converted to RGB without a colour profile.", "CMYK wurde ohne Farbprofil in RGB umgewandelt."),
    ("psd.read.indexed-converted", "The indexed palette was expanded to RGB.", "Die indizierte Palette wurde in RGB aufgelöst."),
    ("psd.read.legacy-name", "A layer name without Unicode lost non-ASCII characters.", "Ein Ebenenname ohne Unicode verlor Zeichen außerhalb von ASCII."),
    ("psd.read.unknown-blend", "An unknown blend mode is kept as it is.", "Ein unbekannter Mischmodus bleibt unverändert erhalten."),
    ("psd.read.unbalanced-group", "A layer group was not closed properly.", "Eine Ebenengruppe war nicht sauber abgeschlossen."),
    ("psd.read.conflicting-section-dividers", "A layer contains conflicting section dividers.", "Eine Ebene enthält widersprüchliche Abschnittsmarkierungen."),
];

/// 🔔️ Something a reader changed or could not interpret; `detail` names the layer or mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PsdNotice {
    pub code: &'static str,
    pub detail: String,
}

impl PsdNotice {
    /// 💬️ The sentence in `language`.
    pub fn message(&self, language: PsdLanguage) -> &'static str {
        PSD_NOTICES.iter().find(|(code, _, _)| *code == self.code).map_or("", |(_, en, de)| if language == PsdLanguage::En { en } else { de })
    }
}
