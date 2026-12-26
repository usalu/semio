"""👥️ Members of a composed document open by their history head: writes the change and its law into the build copy (and
nowhere else). Run after head-apply.py; rerunnable. `--check` verifies the anchors, `--revert` puts back the files the
first apply kept, `--list` names them, `--to DIR` rehearses on copies."""
import json, pathlib, shutil, sys

root = pathlib.Path("/Users/ueli/Documents/semio")
copy = pathlib.Path(sys.argv[sys.argv.index("--to") + 1]) if "--to" in sys.argv else root / ".cache/native-mcp/src"
scratch = pathlib.Path(__file__).parent / "scratch-members"
M = "🧰️framework/🛍️products/💻️os/🔨️modules/"
OPEN = M + "🏪️store/🧩️composition/🚪️open/🏭️operation/"
LAW = M + "🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-3/🧷️composed-checkpoint-commit/"
operation, manifest, law = OPEN + "🦀️.rs", OPEN + "📦️packages/🦀️rust/Cargo.toml", LAW + "🦀️.rs"
if "--list" in sys.argv:
    print("\n".join([operation, manifest, law, LAW + "member-head-law.rs", LAW + "members.json", "Cargo.lock"]))
    raise SystemExit

kept = root / ".cache/native-mcp/members-backup" if "--to" not in sys.argv else copy / ".members-backup"
created = [LAW + "member-head-law.rs", LAW + "members.json"]
changed = [operation, manifest, law, "Cargo.lock"]
if "--revert" in sys.argv:
    for index, path in enumerate(changed):
        if (kept / str(index)).exists():
            shutil.copyfile(kept / str(index), copy / path)
    for path in created:
        (copy / path).unlink(missing_ok=True)
    shutil.rmtree(kept, ignore_errors=True)
    print("reverted")
    raise SystemExit
if "--check" not in sys.argv:
    kept.mkdir(parents=True, exist_ok=True)
    for index, path in enumerate(changed):
        if not (kept / str(index)).exists() and (copy / path).exists():
            shutil.copyfile(copy / path, kept / str(index))

texts = {}


def edit(path, pairs):
    text = texts.get(path) or (copy / path).read_text()
    for old, new in pairs:
        if new in text:
            continue
        assert text.count(old) == 1, (path, old[:90], text.count(old))
        text = text.replace(old, new)
    texts[path] = text


source = (scratch / "operation.rs").read_text()
helper = source[source.index("/// 📇️ The history head of a member's saved history bytes"):]
helper = helper[:helper.index("\n}\n") + 4]
HYDRATION = "semio_os_store_document::persisted_document_hydration::"
text = (copy / operation).read_text()
if "member_history_head" not in text:
    for old, new in [
        ("    decoded_history: ManuallyDrop<Option<semio_os_spr::HistoryLog>>,", "    decoded_history: ManuallyDrop<Option<semio_os_spr::HistoryLog>>,\n    /// 📇️ The verified history head of the member's saved bytes, offered to its hydration.\n    head: Option<" + HYDRATION + "HydrationHead<P>>,"),
        ("Ready if self.history_receiving.as_ref().unwrap().terminal_is_empty()=>{self.history_receiving.take();self.phase=Phase::BeginHydration;", "Ready if self.history_receiving.as_ref().unwrap().terminal_is_empty()=>{self.history_receiving.take();let source=self.witness.as_mut().unwrap().original_history_source(cx).map_err(member_admission_diagnostic)?;self.head=member_history_head::<P>(&source);self.phase=Phase::BeginHydration;"),
        ("                *self.hydration = Some(hydration);", "                *self.hydration = Some(hydration);\n                if let Some(head) = self.head.take() {\n                    self.hydration.as_mut().expect(\"member persisted hydration remains retained\").open_from_head(head);\n                }"),
    ]:
        assert text.count(old) == 1, (old[:90], text.count(old))
        text = text.replace(old, new)
    import re
    text, constructors = re.subn(r"(decoded_history: ?ManuallyDrop::new\(None\),)", r"\1head:None,", text)
    assert constructors == 2, constructors
    first = text.index("\nimpl<") + 1
    text = text[:first] + helper + "\n" + text[first:]
texts[operation] = text
edit(manifest, [("semio-os-spr = {", "semio-framework-async = { workspace = true }\nsemio-os-spr = {")]) if "semio-framework-async" not in (copy / manifest).read_text() else None
marker = "    /// ⏪️ A load over a composed document"
edit(law, [(marker, '    include!("member-head-law.rs");\n\n' + marker)]) if "member-head-law.rs" not in (copy / law).read_text() else None
if "--check" not in sys.argv:
    for path, text in texts.items():
        (copy / path).write_text(text)
    for name in ("member-head-law.rs", "members.json"):
        (copy / LAW).mkdir(parents=True, exist_ok=True)
        shutil.copyfile(scratch / name, copy / LAW / name)
print("anchors hold" if "--check" in sys.argv else "applied")
