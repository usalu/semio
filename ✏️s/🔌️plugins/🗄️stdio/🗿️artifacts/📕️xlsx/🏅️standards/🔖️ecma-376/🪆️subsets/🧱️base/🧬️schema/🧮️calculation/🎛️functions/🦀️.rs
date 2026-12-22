//! 🎛️ Shares the implemented worksheet function names and their calculation capabilities.

pub(super) struct WorksheetFunction {
    name: &'static str,
    pub(super) dependencies: bool,
    pub(super) stable_cache: bool,
    pub(super) array_formula: bool,
}

include!(concat!(env!("OUT_DIR"), "/worksheet_functions.rs"));

/// 🔤️ Lists implemented worksheet function names in the spelling used by XLSX formulas.
pub fn worksheet_function_names() -> impl ExactSizeIterator<Item = &'static str> {
    FUNCTIONS.iter().map(|entry| entry.name)
}

pub(super) fn function(name: &str) -> Option<&'static WorksheetFunction> {
    FUNCTIONS.binary_search_by(|entry| entry.name.cmp(name)).ok().map(|index| &FUNCTIONS[index])
}
