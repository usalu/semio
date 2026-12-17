from pathlib import Path

target = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🚪️io/📝️text/📸️snapshot/🧵️document-cursor/🦀️.rs")
original = target.read_text()
fixture = target.with_name("funded-stack.json")
anchor = "    /// 📏️ Source bytes scanned or consumed so far.\n"
assert original.count(anchor) == 1 and "fn reserve_initial_open_stack" not in original
step_anchor = "/// 🧵️ What one bounded advance of an [`XmlDocumentCursor`] produced.\n"
assert original.count(step_anchor) == 1
assert not fixture.exists()
fragment = Path(__file__).with_name("xml-open-stack-funded-method.rs").read_text()
test = Path(__file__).with_name("xml-open-stack-funded-test.rs").read_text()
assert target.read_text() == original
fixture.write_text(Path(__file__).with_name("xml-open-stack-funded.json").read_text())
tag_capture = Path(__file__).with_name("xml-tag-capture-candidate.rs").read_text() + "\n" + Path(__file__).with_name("xml-tag-accumulator-candidate.rs").read_text()
step = "/// 🚧️ Outcome of an XML turn guarded against unfunded collection and text growth.\npub enum XmlStackAdvance { NoWork, NeedsOpenSlot, NeedsTextBuffer, NeedsTextCapacity, NeedsChildSlot, Advanced(XmlCursorStep) }\n\n"
target.write_text(original.replace(step_anchor, tag_capture + "\n" + step + step_anchor).replace(anchor, fragment + "\n" + anchor) + "\n" + test)
print(target)
