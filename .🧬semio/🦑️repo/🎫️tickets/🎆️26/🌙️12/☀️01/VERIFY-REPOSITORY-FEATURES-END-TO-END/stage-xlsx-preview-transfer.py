"""🔧 Prepare the XLSX preview transfer while retaining every input on refusal."""
from pathlib import Path

root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema")
address = root / "💡️inferences/🧭️cell-address/🦀️.rs"
vacancy = root / "💡️inferences/🧭️cell-address/🧮️array-groups/🕳️vacancy/🦀️.rs"
preview = root / "🧬️mutations/🧭️canonical-edit/🦀️.rs"
laws = root / "🧬️mutations/🧪️tests/🔬️array-create/🦀️.rs"


def replace(source, old, new):
    """🔎 Refuse a stale or ambiguous source location."""
    assert source.count(old) == 1, old
    return source.replace(old, new)


def transform(current=None):
    """🪡 Compose the transfer with staged retirement changes when supplied."""
    get = lambda path: current[path] if current is not None and path in current else path.read_text()
    a = get(address)
    a = replace(a, "impl XlsxWorksheetAuthority {", """impl XlsxWorksheetAuthority {
    /// 🔎 Checks the bound workbook without consuming the owned address.
    pub fn matches_snapshot(&self, snapshot: &std::sync::Arc<XlsxSnapshot>) -> bool {
        self.snapshot.as_ptr() == std::sync::Arc::as_ptr(snapshot)
    }
""")
    a = replace(a, "self.snapshot.as_ptr() != std::sync::Arc::as_ptr(snapshot)", "!self.matches_snapshot(snapshot)")
    a = replace(a, "    /// 📉️ Quotes the allocation freed by the next retirement turn.", '''    /// 🧷 Releases the weak binding after scratch storage drains and while the strong owner stays live.
    pub fn retire_snapshot_binding(&mut self, snapshot: &std::sync::Arc<XlsxSnapshot>) -> Result<(), &'static str> {
        self.check_snapshot(snapshot)?;
        if self.next_release_bytes() != 0 { return Err("worksheet scratch retirement is incomplete"); }
        self.closing = true;
        self.snapshot = None;
        Ok(())
    }

    /// 📉️ Quotes the allocation freed by the next retirement turn.''')
    v = get(vacancy)
    start = v.index("pub fn validate_array_creation_bounds")
    end = v.index("/// 🛡️ Checks merge", start)
    old = v[start:end]
    v = replace(v, old, old.replace("Result<(), String>", "Result<(), &'static str>").replace('rectangle".into()', 'rectangle"'))

    p = get(preview)
    p = replace(p, "    validate_array_creation_bounds(array_creation_bounds(create))", "    validate_array_creation_bounds(array_creation_bounds(create)).map_err(str::to_owned)")
    start = p.index("    /// 📨️ Starts vacancy scanning")
    end = p.index("    /// ⏭️ Advances formula content", start)
    p = replace(p, p[start:end], """    /// 📨 Takes the worksheet address and formula only after checking both original payloads.
    /// The caller funds the fixed owner transfers and keeps the Store read alive for the shared alias.
    pub fn take_from_worksheet(
        snapshot: &Arc<XlsxSnapshot>, worksheet: &mut Option<cell_address::XlsxWorksheetAuthority>,
        bounds: (u32, u32, u32, u32), formula: &mut Option<String>,
    ) -> Result<Self, &'static str> {
        let authority = worksheet.as_ref().ok_or("missing worksheet authority")?;
        if !authority.matches_snapshot(snapshot) { return Err("worksheet authority has a different snapshot"); }
        validate_array_creation_bounds(bounds)?;
        if formula.is_none() { return Err("missing array formula"); }
        let (worksheet, part_index) = worksheet.take().expect("checked worksheet authority").into_parts(snapshot).expect("checked workbook owner");
        let (first_row, first_col, last_row, last_col) = bounds;
        let creation = ArrayCreation { worksheet, first_row, first_col, last_row, last_col, formula: formula.take().expect("checked formula") };
        Ok(Self::at_validated_part(Arc::clone(snapshot), creation, part_index, bounds))
    }

    fn at_verified_part(snapshot: Arc<XlsxSnapshot>, creation: ArrayCreation, part_index: usize) -> Result<Self, String> {
        let bounds = array_creation_bounds(&creation);
        validate_array_creation_bounds(bounds)?;
        Ok(Self::at_validated_part(snapshot, creation, part_index, bounds))
    }

    fn at_validated_part(snapshot: Arc<XlsxSnapshot>, creation: ArrayCreation, part_index: usize, bounds: (u32, u32, u32, u32)) -> Self {
        Self { snapshot, creation: Some(creation), part_index, vacancy: ArrayCreationVacancyCursor::new(bounds), content: Some(FormulaContentCursor::default()), refused: false }
    }

""")

    t = get(laws)
    old = "        let mut adjacent_preview = ArrayCreationPreview::from_worksheet(owner, verified, (2, 2, 4, 2), adjacent.formula.clone()).unwrap();"
    t = replace(t, old, """        let mut verified = Some(verified);
        let mut formula = Some(adjacent.formula.clone());
        let backing = formula.as_ref().unwrap().as_ptr();
        assert!(ArrayCreationPreview::take_from_worksheet(&owner, &mut verified, (0, 2, 4, 2), &mut formula).is_err());
        assert!(verified.is_some());
        assert_eq!(formula.as_ref().unwrap().as_ptr(), backing);
        let mut adjacent_preview = ArrayCreationPreview::take_from_worksheet(&owner, &mut verified, (2, 2, 4, 2), &mut formula).unwrap();
        assert!(verified.is_none());
        assert!(formula.is_none());""")
    return {address:a, vacancy:v, preview:p, laws:t}


if __name__ == "__main__":
    print(f"Staged transfer validated against {len(transform())} live source files")
