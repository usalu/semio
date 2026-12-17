//! 🔩 Explicit Part 18 fitting diameter designation.

/// 📏️ The published connection-diameter designation, without interpreting the diameter text.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Designation { Scope, Nominal, Outside, Unverified }

/// 🔎️ Classifies only an actual record under the dated current Part 18 correction.
/// 🔗️ https://www.vdi3805.eu/fileadmin/user_upload/vdi3805/vdi_3805_18_flaechenheizungkuehlung_042019.pdf#page=15
pub(crate) fn classify(sheet: u16, current: bool, year: u16, month: u8, family: &str, value: Option<&str>) -> Designation {
    if sheet != 18 || !current || !(1..=12).contains(&month) || u32::from(year) * 100 + u32::from(month) < 201904 || family != "710.12" {
        return Designation::Scope;
    }
    match value.map(str::trim) {
        Some("DN") => Designation::Nominal,
        Some("DA") => Designation::Outside,
        _ => Designation::Unverified,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn published_neutral_cases() {
        for line in include_str!("cases.tsv").lines().skip(1) {
            let c: Vec<_> = line.split('\t').collect();
            let actual = classify(c[0].parse().unwrap(), c[1] == "1", c[2].parse().unwrap(), c[3].parse().unwrap(), c[4], Some(c[5]));
            assert_eq!(format!("{actual:?}"), c[6]);
        }
        assert_eq!(classify(18, true, 2020, 1, "710.12", None), Designation::Unverified);
    }
}
