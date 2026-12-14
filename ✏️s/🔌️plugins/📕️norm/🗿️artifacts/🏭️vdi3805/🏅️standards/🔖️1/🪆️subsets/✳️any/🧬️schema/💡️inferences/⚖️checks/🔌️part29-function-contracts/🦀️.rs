//! 🔌 Published VDI 3805 Part 29 interfaces in corrections 29-0001 to 29-0004.

/// 🎚️ A REAL parameter and its role in the published positional interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part29Parameter {
    pub name: &'static str,
    pub unit: &'static str,
    pub output: bool,
}

impl Part29Parameter {
    const fn new(name: &'static str, unit: &'static str, output: bool) -> Self {
        Self { name, unit, output }
    }
}

/// 🧾 A correction's function name, return size and ordered parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part29Function {
    pub correction: &'static str,
    pub symbol: &'static str,
    pub titles: [&'static str; 2],
    pub parameters: &'static [Part29Parameter],
}

impl Part29Function {
    pub const RETURN_CHARACTERS: u16 = 256;

    /// 🔤 The published positional declaration with its character return width.
    pub fn signature(self) -> String {
        let arguments = self.parameters.iter().map(|parameter| parameter.name).collect::<Vec<_>>().join(", ");
        format!("CHARACTER({}) FUNCTION {}({arguments})", Self::RETURN_CHARACTERS, self.symbol)
    }

    /// ↔️ Positional REAL argument list with the role and unit shown beside each name.
    pub fn parameter_list(self, input_label: &str, output_label: &str) -> String {
        self.parameters.iter().map(|p| {
            let role = if p.output { output_label } else { input_label };
            format!("{} · {role} · {}", p.name, p.unit)
        }).collect::<Vec<_>>().join(" / ")
    }
}

const T: &str = "°C";
const P: &str = "hPa";
const TIME: &str = "a";

pub const PART29_FUNCTIONS: &[Part29Function] = &[
    Part29Function {
        correction: "29-0001", symbol: "P29_Laengenausdehnung",
        titles: ["Composite pipe length change", "Längenänderung bei Verbundrohren"],
        parameters: &[
            Part29Parameter::new("InstallationsTemp", T, false),
            Part29Parameter::new("MaxAmbienteTemp", T, false),
            Part29Parameter::new("MinAmbienteTemp", T, false),
            Part29Parameter::new("MaxFlowTemp", T, false),
            Part29Parameter::new("MinFlowTemp", T, false),
            Part29Parameter::new("RelLaengenaenderung", "mm/m", true),
        ],
    },
    Part29Function {
        correction: "29-0002", symbol: "P29_LifeTime",
        titles: ["Service life at given temperature and pressure", "Standzeit bei gegebener Temperatur und gegebenem Druck"],
        parameters: &[
            Part29Parameter::new("MaxTemp", T, false),
            Part29Parameter::new("MaxPressure", P, false),
            Part29Parameter::new("LifeTime", TIME, true),
        ],
    },
    Part29Function {
        correction: "29-0003", symbol: "P29_MaxBetriebstemperatur",
        titles: ["Maximum operating temperature", "Maximale Betriebstemperatur"],
        parameters: &[
            Part29Parameter::new("LifeTime", TIME, false),
            Part29Parameter::new("MaxPressure", P, false),
            Part29Parameter::new("MaxTemp", T, true),
        ],
    },
    Part29Function {
        correction: "29-0004", symbol: "P29_MaxBetriebsdruck",
        titles: ["Maximum operating pressure", "Maximaler Betriebsdruck"],
        parameters: &[
            Part29Parameter::new("MaxTemp", T, false),
            Part29Parameter::new("MaxPressure", P, true),
            Part29Parameter::new("LifeTime", TIME, false),
        ],
    },
];

/// 🗓️ Published applicability for the positively selected current 2020-07 edition.
pub fn part29_function_scope(sheet: u16, month: u32, current: bool) -> bool {
    sheet == 29 && current && month >= 202604 && (1..=12).contains(&(month % 100))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn published_interfaces_apply_to_the_current_edition_from_april_2026() {
        for (sheet, month, current, expected) in [(29, 202603, true, false), (29, 202604, true, true),
            (29, 202605, true, true), (29, 202613, true, false), (29, 202604, false, false), (27, 202604, true, false)] {
            assert_eq!(part29_function_scope(sheet, month, current), expected);
        }
    }

    #[test]
    fn published_signature_matches_each_ordered_argument_and_role() {
        let mut observed = vec![];
        for declaration in PART29_FUNCTIONS {
            for (position, parameter) in declaration.parameters.iter().enumerate() {
                let role = if parameter.output { "out" } else { "in" };
                observed.push(format!("{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    declaration.correction, declaration.symbol, position + 1, parameter.name,
                    parameter.unit, role, Part29Function::RETURN_CHARACTERS));
            }
        }
        let expected = include_str!("../🧪️tests/🔣️part29-functions.tsv").lines().skip(1).collect::<Vec<_>>();
        assert_eq!(observed, expected);
    }
}
