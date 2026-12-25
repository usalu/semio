//! 🗣️ Every sentence a bitmap edit reports, English then German: the shell shows a message as it is written, after its own worded
//! code, so each one carries both languages. The direct diffs and the retained applier read this one table.

use std::fmt::{Display, Formatter, Result};

/// 🗣️ One sentence in each language, `{}` marking the places both fill in the same order.
pub struct Sentence {
    pub en: &'static str,
    pub de: &'static str,
}

impl Sentence {
    /// ✍️ The sentence with its places filled.
    pub fn with<'a>(&'a self, values: &'a [&'a dyn Display]) -> Filled<'a> {
        Filled { sentence: self, values }
    }
}

/// ✍️ A sentence and the values of its places, written without an intermediate allocation.
pub struct Filled<'a> {
    sentence: &'a Sentence,
    values: &'a [&'a dyn Display],
}

impl Filled<'_> {
    /// 🈳️ One language's sentence with the places filled.
    fn one(&self, f: &mut Formatter<'_>, template: &str) -> Result {
        let mut values = self.values.iter();
        for (at, part) in template.split("{}").enumerate() {
            if at > 0 {
                if let Some(value) = values.next() {
                    value.fmt(f)?;
                }
            }
            f.write_str(part)?;
        }
        Ok(())
    }
}

impl Display for Filled<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        self.one(f, self.sentence.en)?;
        f.write_str(" / ")?;
        self.one(f, self.sentence.de)
    }
}

pub const CHANNEL_RANGE: Sentence = Sentence { en: "Palette colour channels must be between 0 and 255.", de: "Die Kanäle einer Palettenfarbe müssen zwischen 0 und 255 liegen." };
pub const INPUT_ZERO_EDGE: Sentence = Sentence { en: "An input bitmap may not have a zero edge.", de: "Eine Eingabe-Bitmap darf keine Kante der Länge null haben." };
pub const OUTPUT_ZERO_EDGE: Sentence = Sentence { en: "An output bitmap may not have a zero edge.", de: "Eine Ausgabe-Bitmap darf keine Kante der Länge null haben." };
pub const INPUT_EDGE_LIMIT: Sentence = Sentence { en: "An input edge may not exceed {}.", de: "Eine Eingabekante darf höchstens {} lang sein." };
pub const OUTPUT_EDGE_LIMIT: Sentence = Sentence { en: "An output edge may not exceed {}.", de: "Eine Ausgabekante darf höchstens {} lang sein." };
pub const REGION_LENGTH: Sentence = Sentence { en: "The region payload holds {} bytes, not {}×{}.", de: "Der Bereich enthält {} Byte statt {}×{}." };
pub const REGION_OUTSIDE: Sentence = Sentence { en: "The region falls outside the {}×{} input bitmap.", de: "Der Bereich liegt außerhalb der {}×{} großen Eingabe." };
pub const PALETTE_PAST_END: Sentence = Sentence { en: "Palette index {} is past the end of a {}-entry palette.", de: "Palettenindex {} liegt hinter dem Ende einer Palette mit {} Einträgen." };
pub const PALETTE_FULL: Sentence = Sentence { en: "A palette may hold at most {} colours.", de: "Eine Palette fasst höchstens {} Farben." };
pub const PALETTE_NO_COLOUR: Sentence = Sentence { en: "The palette has no colour at index {}.", de: "Die Palette hat keine Farbe mit dem Index {}." };
pub const PALETTE_LAST_COLOUR: Sentence = Sentence { en: "A bitmap keeps at least one palette colour.", de: "Eine Bitmap behält mindestens eine Palettenfarbe." };
pub const PALETTE_REFERENCED: Sentence = Sentence { en: "Palette colour {} is still painted, pinned or allowed.", de: "Palettenfarbe {} ist noch gemalt, angeheftet oder erlaubt." };
pub const PALETTE_UNKNOWN: Sentence = Sentence { en: "Palette index {} is not in this document's palette.", de: "Palettenindex {} steht nicht in der Palette dieses Dokuments." };
pub const PATTERN_SIZE_RANGE: Sentence = Sentence { en: "The pattern size must be between {} and {}.", de: "Die Mustergröße muss zwischen {} und {} liegen." };
pub const SYMMETRY_RANGE: Sentence = Sentence { en: "The symmetry count must be between {} and {}.", de: "Die Zahl der Symmetrien muss zwischen {} und {} liegen." };
pub const GROUND_UNKNOWN: Sentence = Sentence { en: "Ground colour {} is not in this document's palette.", de: "Die Bodenfarbe {} steht nicht in der Palette dieses Dokuments." };
pub const PIN_SHAPE: Sentence = Sentence { en: "A pin edit must name a rectangle with one word per pixel.", de: "Eine Anheftung muss ein Rechteck mit einem Wort je Pixel nennen." };
pub const RESTRICTION_SHAPE: Sentence = Sentence { en: "A restriction must name a rectangle with one word per pixel.", de: "Eine Einschränkung muss ein Rechteck mit einem Wort je Pixel nennen." };
pub const SOLUTION_SHAPE: Sentence = Sentence { en: "A pinned solution must list a rectangle from the origin in row-major order.", de: "Eine angeheftete Lösung muss ein Rechteck ab dem Ursprung zeilenweise auflisten." };
pub const COLOUR_ORDER: Sentence = Sentence { en: "Allowed colours must be unique and ascending.", de: "Erlaubte Farben müssen eindeutig und aufsteigend sein." };
pub const COLOUR_SET_MISSING: Sentence = Sentence { en: "Every named pixel needs one of the payload's colour sets.", de: "Jedes genannte Pixel braucht einen der mitgelieferten Farbsätze." };
pub const STROKE_LENGTH: Sentence = Sentence { en: "A stroke carries 1 to {} points, not {}.", de: "Ein Strich hat 1 bis {} Punkte, nicht {}." };
pub const STROKE_OUTSIDE: Sentence = Sentence { en: "No stroke cell lies inside the {}×{} input sample.", de: "Keine Strichzelle liegt im {}×{} großen Eingabemuster." };
pub const STROKE_CLIPPED: Sentence = Sentence { en: "Stroke cells outside the {}×{} input sample are skipped.", de: "Strichzellen außerhalb des {}×{} großen Eingabemusters werden übersprungen." };
pub const BASE_UNDECODABLE: Sentence = Sentence { en: "The base input pixel buffer does not decode.", de: "Der bisherige Pixelpuffer der Eingabe lässt sich nicht lesen." };
pub const STROKE_REGION_UNREADABLE: Sentence = Sentence { en: "The stroke region does not read from the base buffer.", de: "Der Strichbereich lässt sich nicht aus dem bisherigen Puffer lesen." };
pub const SEED_HELD: Sentence = Sentence { en: "Seed is already {}.", de: "Der Startwert ist bereits {}." };
pub const INPUT_SIZE_HELD: Sentence = Sentence { en: "The input is already {}×{}.", de: "Die Eingabe ist bereits {}×{} groß." };
pub const OUTPUT_SIZE_HELD: Sentence = Sentence { en: "The output is already {}×{}.", de: "Die Ausgabe ist bereits {}×{} groß." };
pub const MODEL_HELD: Sentence = Sentence { en: "The model already holds those parameters.", de: "Das Modell hat diese Parameter bereits." };
pub const SOLVER_HELD: Sentence = Sentence { en: "The solver already holds those settings.", de: "Der Löser hat diese Einstellungen bereits." };
pub const COLOUR_HELD: Sentence = Sentence { en: "Palette colour {} already holds that value.", de: "Palettenfarbe {} hat diesen Wert bereits." };
pub const PIN_HELD: Sentence = Sentence { en: "({}, {}) is already pinned to colour {}.", de: "({}, {}) ist bereits an Farbe {} angeheftet." };
pub const REGION_HELD: Sentence = Sentence { en: "The region already holds these pixels.", de: "Der Bereich enthält diese Pixel bereits." };
pub const STROKE_HELD: Sentence = Sentence { en: "Every stroke cell already holds this colour.", de: "Jede Strichzelle hat diese Farbe bereits." };
pub const ASSIGNMENT_HELD: Sentence = Sentence { en: "The output already carries this pin assignment.", de: "Die Ausgabe trägt diese Anheftungen bereits." };
pub const RESTRICTIONS_HELD: Sentence = Sentence { en: "The output already carries these restrictions.", de: "Die Ausgabe trägt diese Einschränkungen bereits." };
pub const PINS_SKIPPED: Sentence = Sentence { en: "{} pixel(s) can no longer take this pin edit and were skipped, first at ({}, {}).", de: "{} Pixel können diese Anheftung nicht mehr annehmen und wurden übersprungen, zuerst bei ({}, {})." };
pub const RESTRICTION_SKIPPED: Sentence = Sentence { en: "{} pixel(s) can no longer take this restriction as made and were skipped or narrowed, first at ({}, {}).", de: "{} Pixel können diese Einschränkung nicht mehr wie gewählt annehmen und wurden übersprungen oder verengt, zuerst bei ({}, {})." };
pub const PINS_RELEASED: Sentence = Sentence { en: "{} pin(s) the new restriction excludes were released, first at ({}, {}).", de: "{} Anheftungen, die die neue Einschränkung ausschließt, wurden gelöst, zuerst bei ({}, {})." };
pub const CELLS_CROPPED: Sentence = Sentence { en: "{} pinned or restricted pixel(s) fell outside the new output and were removed.", de: "{} angeheftete oder eingeschränkte Pixel lagen außerhalb der neuen Ausgabe und wurden entfernt." };
pub const WINDOW_HELD: Sentence = Sentence { en: "The window configuration already holds that value.", de: "Die Fensterkonfiguration hat diesen Wert bereits." };
