//! 🗣️ The stored choice values of DIN EN 16798 in the words of the editor, so that no text of a check shows a reader the stored spelling; the law `the_words_of_a_check_are_the_labels_of_the_editor` ties them to its labels.

use super::*;

/// 🗣️ One stored value with its English and German words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChoiceWord {
    pub value: &'static str,
    pub en: &'static str,
    pub de: &'static str,
}

/// 🏷️ One choice field with its label and the values a remedy offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChoiceField {
    pub field: &'static str,
    pub en: &'static str,
    pub de: &'static str,
    pub words: &'static [ChoiceWord],
}

const fn word(value: &'static str, en: &'static str, de: &'static str) -> ChoiceWord {
    ChoiceWord { value, en, de }
}

pub const USAGE_TYPE: ChoiceField = ChoiceField {
    field: "usageType",
    en: "Usage type",
    de: "Nutzungsart",
    words: &[
        word("office", "Office", "Büro"),
        word("residential", "Residential, room unspecified", "Wohnen, Raum nicht bestimmt"),
        word("classroom", "Classroom", "Unterrichtsraum"),
        word("meeting", "Meeting room", "Besprechungsraum"),
        word("retail", "Retail", "Handel"),
        word("kitchen", "Kitchen", "Küche"),
        word("corridor", "Corridor", "Flur"),
    ],
};

pub const COMFORT_CATEGORY: ChoiceField = ChoiceField {
    field: "comfortCategory",
    en: "Comfort category",
    de: "Komfortkategorie",
    words: &[
        word("I", "I – high expectation", "I – hohe Erwartung"),
        word("II", "II – normal expectation", "II – normale Erwartung"),
        word("III", "III – moderate expectation", "III – mäßige Erwartung"),
        word("IV", "IV – low expectation", "IV – geringe Erwartung"),
    ],
};

pub const POLLUTION_CLASS: ChoiceField = ChoiceField {
    field: "pollutionClass",
    en: "Building pollution class",
    de: "Gebäude-Schadstoffklasse",
    words: &[
        word("very_low", "Very low pollution", "Sehr niedrige Schadstoffbelastung"),
        word("low", "Low pollution", "Niedrige Schadstoffbelastung"),
        word("non_low", "Non-low pollution", "Nicht niedrige Schadstoffbelastung"),
    ],
};

pub const COMFORT_MODEL: ChoiceField = ChoiceField {
    field: "comfortModel",
    en: "Comfort evaluation model",
    de: "Komfortbewertungsmodell",
    words: &[
        word("fixed_hvac", "Fixed HVAC (PMV/PPD)", "Feste HVAC-Grenzen (PMV/PPD)"),
        word("adaptive", "Adaptive (Annex B.2)", "Adaptiv (Anhang B.2)"),
        word("fixed_hvac_seasonal_operating", "Fixed HVAC: winter heating and summer mechanical cooling confirmed", "Feste HVAC-Grenzen: Winterheizung und mechanische Sommerkühlung bestätigt"),
        word("fixed_hvac_personal_fan", "Fixed HVAC: workplace fan control and adjustable clothing confirmed", "Feste HVAC-Grenzen: Ventilatorregelung am Arbeitsplatz und anpassbare Bekleidung bestätigt"),
    ],
};

pub const VENT_METHOD: ChoiceField = ChoiceField {
    field: "ventMethod",
    en: "Ventilation design method (EN 16798-1 §6.3)",
    de: "Lüftungsauslegungsmethode (EN 16798-1 §6.3)",
    words: &[
        word("method_1_perceived_air_quality", "Method 1 – perceived air quality (Tables B.6/B.7)", "Methode 1 – empfundene Luftqualität (Tabellen B.6/B.7)"),
        word("method_2_limit_concentration", "Method 2 – limit substance concentration", "Methode 2 – Grenzkonzentration (Stoff)"),
        word("method_3_predefined_rates", "Method 3 – predefined outdoor-air rates", "Methode 3 – vorgegebene Außenluftraten"),
    ],
};

pub const SYSTEM_TYPE: ChoiceField = ChoiceField {
    field: "systemType",
    en: "System type",
    de: "Anlagentyp",
    words: &[
        word("central_mech", "Central mechanical", "Zentrale mechanische Lüftung"),
        word("decentral_mech", "Decentral mechanical", "Dezentrale mechanische Lüftung"),
        word("natural", "Natural ventilation", "Natürliche Lüftung"),
    ],
};

pub const ODA_CLASS: ChoiceField = ChoiceField {
    field: "odaClass",
    en: "Outdoor air (ODA) class",
    de: "Außenluftklasse (ODA)",
    words: &[
        word("ODA1", "ODA 1 – clean outdoor air", "ODA 1 – reine Außenluft"),
        word("ODA2", "ODA 2 – dusty outdoor air", "ODA 2 – staubhaltige Außenluft"),
        word("ODA3", "ODA 3 – very high concentrations", "ODA 3 – sehr hohe Konzentrationen"),
        word("ODA4", "ODA 4 – extremely high concentrations (ISO 16890-1)", "ODA 4 – extrem hohe Konzentrationen (ISO 16890-1)"),
    ],
};

pub const FILTER_SUP_CLASS: ChoiceField = ChoiceField {
    field: "filterSupClass",
    en: "Supply air filter class (ISO 16890)",
    de: "Zuluftfilterklasse (ISO 16890)",
    words: &[
        word("ePM10_50", "ePM10 ≥ 50 %", "ePM10 ≥ 50 %"),
        word("ePM2_5_65", "ePM2.5 ≥ 65 %", "ePM2,5 ≥ 65 %"),
        word("ePM1_55", "ePM1 ≥ 55 %", "ePM1 ≥ 55 %"),
        word("ePM1_80", "ePM1 ≥ 80 %", "ePM1 ≥ 80 %"),
        word("ePM1_80_G", "ePM1 ≥ 80 % + gas filter", "ePM1 ≥ 80 % + Gasfilter"),
    ],
};

/// 🗂️ Every choice field a check names.
pub const CHOICE_FIELDS: [&ChoiceField; 8] = [&USAGE_TYPE, &COMFORT_CATEGORY, &POLLUTION_CLASS, &COMFORT_MODEL, &VENT_METHOD, &SYSTEM_TYPE, &ODA_CLASS, &FILTER_SUP_CLASS];

impl ChoiceField {
    /// 🗣️ The words of `value`; a text that is no value of the field stands as it was entered.
    pub fn named(&self, value: &str) -> LocalizedCopy {
        self.words.iter().find(|word| word.value == value.trim()).map_or_else(|| loc(value, value), |word| loc(word.en, word.de))
    }

    /// 📋️ Every value of the field in words, as a remedy lists them.
    pub fn listed(&self) -> LocalizedCopy {
        let joined = |text: fn(&ChoiceWord) -> &'static str| self.words.iter().map(text).collect::<Vec<_>>().join("; ");
        loc(joined(|word| word.en), joined(|word| word.de))
    }

    /// 🩹️ The stored values a remedy writes.
    pub fn options(&self) -> Vec<String> {
        self.words.iter().map(|word| word.value.to_owned()).collect()
    }
}
