from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
source = Path(sys.argv[1]).read_text()
start = source.find("fn preview(")
if start == -1:
    start = source.index("fn cell(")
end = source.index("pub(super) fn render(", start)
harness = r'''
use std::borrow::Cow;
const MAX_CELL: usize = 16384;
const MAX_POSITION_ID: usize = 1024;
const TOOL: &str = "set-cell";

#[derive(Clone, Copy)]
enum Locale { En, De }
#[derive(Clone, Copy, PartialEq)]
enum Kind { Item, Section }
struct Item { id: String, kind: Kind, description: String }
struct Tender { unpriced: bool, currency: String }
struct FakeField;
struct UiPublicationRevision;
struct PluginAssemblyError;
#[derive(Default)]
struct UiText;
struct WindowedEditableTableCell { value: String, label: String, action: bool, shown: Option<String> }
type UiAssemblyResult<T> = Result<T, PluginAssemblyError>;
const FIELDS: [FakeField;7] = [FakeField, FakeField, FakeField, FakeField, FakeField, FakeField, FakeField];

impl Item {
    fn amount_cents(&self) -> Result<i64, String> { Ok(0) }
}
impl FakeField {
    fn permitted(&self, _: Kind) -> bool { true }
    PLACE_FIELD_VALUE
}
impl PluginAssemblyError {
    fn new(_: &str, _: String) -> Self { Self }
}
impl UiText {
    fn capacity(&self) -> usize { 512 }
}
impl WindowedEditableTableCell {
    fn read_only(value: impl Into<String>, label: impl Into<String>) -> Self { Self { value:value.into(), label:label.into(), action:false, shown:None } }
    fn new(value: impl Into<String>, label: impl Into<String>, _: &str, _: ()) -> Self { Self { value:value.into(), label:label.into(), action:true, shown:None } }
    fn publication_revision(self, _: UiPublicationRevision) -> Self { self }
    fn presentation(mut self, shown: impl Into<String>) -> Self { self.shown = Some(shown.into()); self }
}
mod viewer { pub(super) fn money(_:i64, _: &str, _: super::Locale) -> String { String::new() } }
fn localized(locale: Locale, en: &'static str, de: &'static str) -> &'static str { match locale { Locale::En => en, Locale::De => de } }
fn column(_: Locale, _: usize) -> &'static str { "Description" }
fn arguments(item: &Item, _: &FakeField, _: &str) -> UiAssemblyResult<()> {
    if item.id.len() > UiText.capacity() { return Err(PluginAssemblyError); }
    Ok(())
}
#[test]
fn renders_oversized_description() {
    let tender = Tender { unpriced:false, currency:"CHF".into() };
    let item = Item { id:"x".into(), kind:Kind::Item, description: "Ü🔨".repeat(MAX_CELL) };
    for (locale, witness) in [(Locale::En,"UTF-8 byte limit per field"),(Locale::De,"UTF-8-Byte-Grenze je Feld")] {
        let view = cell(locale,&tender,&item,3,UiPublicationRevision,true).ok().expect("description cell renders");
        assert!(!view.action && view.value.contains(witness) && view.label.contains(witness));
        assert!(view.value.ends_with('…') && view.value.len() <= UiText.capacity());
    }
}

#[test]
fn renders_identifier_over_the_transport_limit() {
    let tender = Tender { unpriced:false, currency:"CHF".into() };
    let item = Item { id:"é".repeat(257), kind:Kind::Item, description:"description".into() };
    for (locale, witness) in [(Locale::En,"UTF-8 byte limit for position IDs"),(Locale::De,"UTF-8-Byte-Grenze für Positions-IDs")] {
        let view = cell(locale,&tender,&item,3,UiPublicationRevision,true).ok().expect("long ID cell renders");
        assert!(!view.action && view.value.contains(witness) && view.label.contains(witness));
    }
}

#[test]
fn previews_an_editable_value_without_truncating_the_draft() {
    let tender = Tender { unpriced:false, currency:"CHF".into() };
    let item = Item { id:"x".into(), kind:Kind::Item, description:"あ".repeat(600) };
    let view = cell(Locale::En,&tender,&item,3,UiPublicationRevision,true).ok().expect("draft renders");
    assert!(view.action && view.value == item.description);
    assert!(view.shown.unwrap().ends_with('…'));
}
'''
implementation = source[start:end].replace("arguments(item, field", "arguments(item, &field")
harness = harness.replace("struct FakeField;", "#[derive(Clone, Copy)]\nstruct FakeField;")
value = "fn value<'a>(&self, item: &'a Item) -> Cow<'a, str> { Cow::Borrowed(&item.description) }" if "let value = field.value(item);" in implementation and "Cow" in source else "fn value(&self, item: &Item) -> String { item.description.clone() }"
harness = harness.replace("PLACE_FIELD_VALUE", value)
harness_path = generated / "position-cell.rs"
harness_path.write_text(harness + implementation)
result = subprocess.run(["rustc", "--edition=2021", "--test", "-A", "warnings", "-o", str(generated / "position-cell"), str(harness_path)], check=False)
sys.exit(result.returncode or subprocess.call([str(generated / "position-cell")]))
