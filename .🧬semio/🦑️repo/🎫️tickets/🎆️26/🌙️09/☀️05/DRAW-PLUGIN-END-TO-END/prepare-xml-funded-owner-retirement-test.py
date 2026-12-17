from pathlib import Path

target = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/🏅️standards/🔖️1.1/🪆️subsets/🧱️base/🚪️io/📝️text/📸️snapshot/🧵️xml-input/🧪️binding.rs")
owner = target.with_name("🦀️.rs")
xml = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🚪️io/📝️text/📸️snapshot/🧵️document-cursor/🦀️.rs")
original = target.read_text()
assert "fn begin_retirement(" in owner.read_text()
assert "fn reserve_initial_text_buffer(" in xml.read_text()
assert "fn cancelled_funded_xml_prefix_retires_stack_and_text_owners" not in original
test = Path(__file__).with_name("xml-funded-owner-retirement-test.rs").read_text()
assert target.read_text() == original
target.write_text(original + "\n" + test)
print(target)
