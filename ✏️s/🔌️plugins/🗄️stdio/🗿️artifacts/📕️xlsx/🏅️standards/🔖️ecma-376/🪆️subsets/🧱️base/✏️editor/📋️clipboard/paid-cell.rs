//! 🪙️ Moves one funded clipboard field into its typed cell without allocating another string.
use super::super::{parse_xlsx_boolean, xlsx_decimal_separator};
use super::{Locale, XlsxCellValue};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use std::mem::size_of;

/// 📏️ Quotes the original field, worst-case string release and typed output headers.
pub fn demand(input: &Option<String>, output: &Option<XlsxCellValue>) -> Result<RetirementDemand, ValueError> {
    if output.is_some() { return Err(ValueError::invariant("clipboard typed recipient is occupied")); }
    let input = input.as_ref().ok_or_else(|| ValueError::invariant("clipboard field is absent"))?;
    let copy_bytes = size_of::<Option<String>>().checked_add(size_of::<Option<XlsxCellValue>>()).and_then(|bytes| bytes.checked_add(input.len())).ok_or_else(|| ValueError::invariant("clipboard field quote overflow"))?;
    Ok(RetirementDemand { copy_bytes, release_bytes: input.capacity(), depth: 1, ..Default::default() })
}

/// ⛽️ Quotes the complete bounded field inspection and in-place prefix movement.
pub fn work_demand(input: &Option<String>) -> Result<u64, ValueError> {
    let input = input.as_ref().ok_or_else(|| ValueError::invariant("clipboard field is absent"))?;
    u64::try_from(input.len()).ok().and_then(|length| length.checked_mul(8)).and_then(|work| work.checked_add(16)).ok_or_else(|| ValueError::invariant("clipboard field work overflow"))
}

fn owned(mut text: String, locale: Option<Locale>) -> XlsxCellValue {
    if text.is_empty() { return XlsxCellValue::Empty; }
    if text.starts_with('\'') { text.remove(0); return XlsxCellValue::InlineString(text); }
    if text.starts_with('=') { text.remove(0); return XlsxCellValue::Formula { expr: text, cached: None }; }
    if let Some(flag) = parse_xlsx_boolean(&text, locale) { return XlsxCellValue::Boolean(flag); }
    let separator = xlsx_decimal_separator(locale);
    let number = if separator == '.' {
        text.parse::<f64>().ok().filter(|number| number.is_finite())
    } else if text.contains('.') {
        None
    } else if let Some(index) = text.find(separator) {
        if text[index + 1..].contains(separator) { None }
        else {
            text.replace_range(index..index + 1, ".");
            let number = text.parse::<f64>().ok().filter(|number| number.is_finite());
            text.replace_range(index..index + 1, ",");
            number
        }
    } else {
        text.parse::<f64>().ok().filter(|number| number.is_finite())
    };
    number.map_or_else(|| XlsxCellValue::InlineString(text), XlsxCellValue::Number)
}

/// 📤️ Transfers one original field exactly once after every physical and work grant is admitted.
pub fn publish(input: &mut Option<String>, output: &mut Option<XlsxCellValue>, locale: Option<Locale>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> {
    let boundary = effect.performed_boundary();
    let result = (|| {
        let demand = demand(input, output)?;
        let work = work_demand(input)?;
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_release_bytes < demand.release_bytes || grant.maximum_depth < demand.depth || effect.remaining_work_units()? < work { return Ok(Default::default()); }
        if !effect.performed(work)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "clipboard field exceeded its work grant")); }
        let text = input.take().expect("funded original clipboard field");
        let capacity = text.capacity();
        let value = owned(text, locale);
        let released_bytes = if matches!(value, XlsxCellValue::Empty | XlsxCellValue::Boolean(_) | XlsxCellValue::Number(_)) { capacity } else { 0 };
        *output = Some(value);
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes, ..Default::default() })
    })();
    let work = effect.performed_since(boundary).expect("clipboard typed publication retains its work receipt");
    RetainedWorkOutcome { result, work }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};

    #[test]
    fn funded_field_publication_matches_the_shared_number_fixture_and_normal_parser() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/📊️sheet-grid/🔣️.json")).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
        let mut wallet = AuthoringWallet::new(grant, 1 << 20);
        for case in fixture["numberNotation"]["cases"].as_array().unwrap() {
            let locale = Locale::parse(case["locale"].as_str().unwrap());
            let text = case["text"].as_str().unwrap();
            let expected = super::super::super::parse_xlsx_cell_value(text, locale);
            let mut input = Some(text.to_string());
            let mut output = None;
            let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
            let turn = wallet.run(denied, 4096, |effect| publish(&mut input, &mut output, locale, effect)).unwrap().unwrap().output;
            assert_eq!(turn.work, 0);
            assert_eq!(input.as_deref(), Some(text));
            let turn = wallet.run(grant, 4096, |effect| publish(&mut input, &mut output, locale, effect)).unwrap().unwrap().output;
            assert!(turn.result.unwrap().fits(grant));
            assert_eq!(output, Some(expected), "{text:?} in {locale:?}");
            assert!(input.is_none());
        }
        for text in ["", "'literal", "=SUM(A1:A2)", "TRUE", "FALSCH", "12,3,4", "not numeric"] {
            for locale in [None, Some(Locale::En), Some(Locale::De)] {
                let expected = super::super::super::parse_xlsx_cell_value(text, locale);
                let mut input = Some(text.to_string());
                let mut output = None;
                wallet.run(grant, 4096, |effect| publish(&mut input, &mut output, locale, effect)).unwrap().unwrap().output.result.unwrap();
                assert_eq!(output, Some(expected), "{text:?} in {locale:?}");
            }
        }
    }
}
