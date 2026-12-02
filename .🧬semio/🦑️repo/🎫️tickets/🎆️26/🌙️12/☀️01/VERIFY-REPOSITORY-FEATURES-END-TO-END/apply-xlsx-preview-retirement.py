from pathlib import Path

root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema")
vacancy = root / "💡️inferences/🧭️cell-address/🧮️array-groups/🕳️vacancy/🦀️.rs"
preview = root / "🧬️mutations/🧭️canonical-edit/🦀️.rs"
test = Path(__file__).with_name("xlsx-preview-retirement-test.rs").read_text()

def replace_once(text, old, new):
    if text.count(old) != 1:
        raise ValueError(f"expected exactly one anchor: {old!r}")
    return text.replace(old, new, 1)

v = vacancy.read_text()
v = replace_once(v, "    closing: bool,\n    complete: bool,", "    closing: bool,\n    retiring: bool,\n    complete: bool,")
v = replace_once(v, "            closing: false,\n            complete: false,", "            closing: false,\n            retiring: false,\n            complete: false,")
v = replace_once(v, "    /// 📉️ Quotes the next allocation released during retirement.\n", """    /// 🛑️ Starts full retirement independently of ordinary overlap storage release.
    pub fn begin_retirement(&mut self) { self.closing = true; self.retiring = true; }

    /// 🚦️ Reports whether full retirement has started.
    pub fn is_retiring(&self) -> bool { self.retiring }

    /// 📨️ Transfers the held diagnostic for separately admitted framework retirement.
    pub fn take_retirement_diagnostic(&mut self) -> Option<String> {
        if !self.retiring { return None; }
        self.groups.failure.take()
    }

    /// ✅️ Reports that no heap allocation remains owned by this vacancy cursor.
    pub fn retirement_ready(&self) -> bool {
        self.retiring && self.groups.failure.is_none() && self.next_release_bytes() == 0
    }

    /// 📉️ Quotes the next allocation released during retirement.
""")
v += "\n" + test
s = preview.read_text()
s = replace_once(s, "        if self.refused { return Err(\"array creation preview was refused\".into()); }", "        if self.refused || self.vacancy.is_retiring() { return Err(\"array creation preview was refused\".into()); }")
s = replace_once(s, "    /// 📦️ Prepares the forward diff for the bound snapshot after vacancy validation and storage retirement.\n", """    /// 🛑️ Starts full retirement and forbids further preview or prepared handoff.
    pub fn begin_retirement(&mut self) { self.vacancy.begin_retirement(); }

    /// 📨️ Transfers the held diagnostic for separately admitted framework retirement.
    pub fn take_retirement_diagnostic(&mut self) -> Option<String> { self.vacancy.take_retirement_diagnostic() }

    /// ✅️ Reports when internal vacancy allocations and its diagnostic have been transferred or released.
    pub fn retirement_ready(&self) -> bool { self.vacancy.retirement_ready() }

    /// 📤️ Transfers both remaining owners after the caller admits the fixed-size transfer.
    /// The caller retires the creation and releases the snapshot alias while the Store read remains alive.
    pub fn into_retirement_parts(self) -> Result<(Arc<XlsxSnapshot>, Option<ArrayCreation>), Self> {
        if !self.retirement_ready() { return Err(self); }
        Ok((self.snapshot, self.creation))
    }

    /// 📦️ Prepares the forward diff for the bound snapshot after vacancy validation and storage retirement.
""")
s = replace_once(s, "        if self.refused || !self.vacancy.is_complete() {", "        if self.refused || self.vacancy.is_retiring() || !self.vacancy.is_complete() {")
s = replace_once(s, "        Self::at_verified_part(snapshot, creation, part_index)", """        let bounds = array_creation_bounds(&creation);
        validate_array_creation_bounds(bounds)?;
        Ok(Self::at_validated_part(snapshot, creation, part_index, bounds))""")
start = s.index("    fn at_verified_part(")
end = s.index("    fn at_validated_part(", start)
s = s[:start] + s[end:]
vacancy.write_text(v)
preview.write_text(s)
