//! 🏷️ The English and German names of the choices of an EN 1999 document for running text, as the options of its JSON schema show them without the remark in brackets.

use semio_s_artifact_norm_en1999_model::{ActionCategory, ActionKind, ActionSource, ConnectionKind, DetailType, FastenerForceMethod, PatchLoadPosition, ProductForm, SectionKind, StiffenerSides, SupportCondition, WeldDirection, WeldProcess};

/// 🏷️ A choice with a name for running text in both languages.
pub trait ChoiceName {
    /// 🗣️ The English and the German name of this value.
    fn names(&self) -> (&'static str, &'static str);
}

/// 🇬🇧️ The English name of `choice` inside a sentence.
pub fn english_name(choice: &impl ChoiceName) -> &'static str {
    choice.names().0
}

/// 🔠️ The English name of `choice` at the start of a text.
pub fn english_title(choice: &impl ChoiceName) -> String {
    let name = english_name(choice);
    name[..1].to_uppercase() + &name[1..]
}

/// 🇩🇪️ The German name of `choice`.
pub fn german_name(choice: &impl ChoiceName) -> &'static str {
    choice.names().1
}

macro_rules! choice_names {
    ($($choice:ident { $($value:ident => $english:literal / $german:literal),+ $(,)? })+) => {
        $(impl ChoiceName for $choice {
            fn names(&self) -> (&'static str, &'static str) {
                match self { $(Self::$value => ($english, $german)),+ }
            }
        })+

        /// 📋️ Every name as `(choice, value, English, German)`.
        pub const CHOICE_NAMES: &[(&str, &str, &str, &str)] = &[$($((stringify!($choice), stringify!($value), $english, $german)),+),+];
    };
}

choice_names! {
    ActionKind { Permanent => "permanent" / "Ständig", Imposed => "imposed" / "Nutzlast", Snow => "snow" / "Schnee", Wind => "wind" / "Wind", Temperature => "temperature" / "Temperatur", Fire => "fire" / "Brand" }
    ActionCategory { SelfWeight => "self-weight" / "Eigengewicht", Office => "office" / "Büro", Snow => "snow" / "Schnee", Wind => "wind" / "Wind" }
    ActionSource { Udl => "line load" / "Streckenlast", External => "characteristic effects" / "Schnittgrößen" }
    ConnectionKind { Bolted => "bolted connection" / "Schraubenverbindung", Welded => "welded connection" / "Schweißverbindung", Combined => "combined bolted and welded" / "Kombiniert geschraubt und geschweißt", Pinned => "pin connection" / "Bolzenverbindung" }
    DetailType { Plain => "plain material" / "Grundwerkstoff", ButtWeld => "butt weld" / "Stumpfnaht", FilletWeld => "fillet weld" / "Kehlnaht", Bolted => "bolted connection" / "Schraubverbindung", Riveted => "riveted connection" / "Nietverbindung", Other => "other detail" / "Sonstiges Detail" }
    FastenerForceMethod { Elastic => "elastic method" / "elastisches Verfahren", InstantaneousCentre => "instantaneous-centre method" / "Momentanpolverfahren" }
    PatchLoadPosition { End => "end" / "Ende", Interior => "interior" / "Innen" }
    ProductForm { Sheet => "sheet, strip, plate" / "Blech, Band, Platte", ExtrudedProfile => "extruded profile" / "Strangpressprofil", ExtrudedTube => "extruded tube" / "Strangpressrohr", ExtrudedBar => "extruded rod/bar" / "Strangpressstange", DrawnTube => "drawn tube" / "Gezogenes Rohr", Forging => "forging" / "Schmiedestück" }
    SectionKind { ExtrudedI => "extruded I-section" / "I-Profil", Channel => "channel section" / "U-Profil", Angle => "angle section" / "Winkelprofil", Rhs => "rectangular hollow section" / "Rechteck-Hohlprofil", Box => "box section" / "Kastenprofil", Chs => "circular hollow section" / "Kreis-Hohlprofil", Free => "free outline" / "Freier Umriss" }
    StiffenerSides { One => "one-sided" / "Einseitig", Two => "two-sided" / "Zweiseitig" }
    SupportCondition { SimplySupported => "simply supported" / "Einfeldträger", Continuous => "continuous" / "Durchlaufträger", Cantilever => "cantilever" / "Kragarm" }
    WeldDirection { Longitudinal => "longitudinal weld" / "Längsnaht", Transverse => "transverse weld" / "Quernaht" }
    WeldProcess { Mig => "MIG" / "MIG", Tig => "TIG" / "WIG" }
}

/// 🏋️ The fields of an action that hold a value, as `(field, English label, German label)` of the form.
pub const ACTION_LABELS: [(&str, &str, &str); 9] = [
    ("gKLine", "Permanent line load g_k", "Ständige Streckenlast g_k"),
    ("qKLine", "Variable line load q_k", "Veränderliche Streckenlast q_k"),
    ("nK", "Characteristic axial force N_k", "Charakteristische Normalkraft N_k"),
    ("vYK", "Characteristic shear force V_y,k", "Charakteristische Querkraft V_y,k"),
    ("vZK", "Characteristic shear force V_z,k", "Charakteristische Querkraft V_z,k"),
    ("mYK", "Characteristic bending moment M_y,k", "Charakteristisches Biegemoment M_y,k"),
    ("mZK", "Characteristic bending moment M_z,k", "Charakteristisches Biegemoment M_z,k"),
    ("torsionK", "Characteristic torque T_k", "Charakteristisches Torsionsmoment T_k"),
    ("localLoadK", "Characteristic patch load F_k", "Charakteristische Einzellast F_k"),
];

/// 🏷️ The English and the German label of the action field `field`, its stored name when it has none.
pub fn action_label(field: &str) -> (&str, &str) {
    ACTION_LABELS.iter().find(|label| label.0 == field).map_or((field, field), |label| (label.1, label.2))
}

/// 🔎️ The internal names in `text`: words with a capital after two small letters (`FilletWeld`, `memberId`) and the short values that are no words. A name in quotation marks is the id of an entry and is left out; the law on field names reads those too.
pub fn internal_names(text: &str) -> Vec<&str> {
    let is_internal = |word: &&str| {
        let letters: Vec<char> = word.chars().collect();
        ["Mig", "Tig", "Rhs", "Chs", "Udl"].contains(word) || letters.windows(3).any(|w| w[0].is_lowercase() && w[1].is_lowercase() && w[2].is_uppercase())
    };
    text.split_whitespace().map(|token| token.trim_start_matches('(')).filter(|token| !token.starts_with(['\'', '`'])).flat_map(|token| token.split(|c: char| !c.is_alphanumeric())).filter(is_internal).collect()
}
