from pathlib import Path
import difflib, hashlib, json
T = Path(__file__).parent
pins = json.loads((T / "ifc-replacement-guard-pins.json").read_text())
def once(s, a, b):
    if s.count(a) != 1: raise ValueError(f"anchor count {s.count(a)}: {a}")
    return s.replace(a,b,1)
path, digest = next(iter(pins.items()))
before = Path(path).read_text()
if hashlib.sha256(before.encode()).hexdigest() != digest: raise ValueError("app preimage changed")
s = before
s = once(s, "let model: Model | undefined;", "let model: Model | undefined;\nlet acceptedEdits = false;\nlet editIdentity: object = {};")
s = once(s, "  draftReplaceCancel.textContent = text.draftReplaceCancel;", "  draftReplaceCancel.textContent = text.draftReplaceCancel;\n  replaceTitle.textContent = text.draftReplaceAccept;\n  replaceMessage.textContent = text.draftReplace;\n  replaceKeep.textContent = text.draftReplaceCancel;\n  replaceConfirm.textContent = text.draftReplaceAccept;")
s = once(s, "function publishOpen(next:", (T / "ifc-replacement-guard-runtime.ts").read_text() + "\nfunction publishOpen(next:")
s = once(s, "  model = { ...next, extrusionByProduct:", "  acceptedEdits = false;\n  editIdentity = {};\n  model = { ...next, extrusionByProduct:")
s = once(s, "sample.onclick = () => void openSource(async control => {", "sample.onclick = () => requestReplacement(async control => {")
s = once(s, "  return { text: await readIfcUtf8(response.body, 0, control), filename: \"wall.ifc\" };\n});", "  return { text: await readIfcUtf8(response.body, 0, control), filename: \"wall.ifc\" };\n}, sample);")
s = once(s, "  if (isIfcEdition(edition)) void openSource(async () => ({ text: createBlankIfc(edition, new Date()) }));", "  const createdAt = new Date();\n  if (isIfcEdition(edition)) requestReplacement(async () => ({ text: createBlankIfc(edition, createdAt) }), newDocument);")
s = once(s, "function openFile(source: File): void {\n  void openSource(async control => {", "function openFile(source: File, origin: HTMLElement = file): void {\n  requestReplacement(async control => {")
s = once(s, "    return { original: opened.source, filename: opened.name };\n  });\n}", "    return { original: opened.source, filename: opened.name };\n  }, origin);\n}")
s = once(s, "if (files.length === 1) openFile(files[0]!);", "if (files.length === 1) openFile(files[0]!, document.activeElement instanceof HTMLElement && document.activeElement !== document.body ? document.activeElement : sample);")
s = once(s, "draftResume.onclick = () => {\n  if (!locale) return;", "draftResume.onclick = () => {\n  if (!locale || replaceModel.open) return;")
s = once(s, "  const originalBinding = current.binding;", "  const originalBinding = current.binding;\n  const savedEdit = editIdentity;")
s = once(s, "        showDraft(\"draftSaved\");", "        if (editIdentity === savedEdit) acceptedEdits = false;\n        showDraft(\"draftSaved\");")
s = once(s, "function showEdit(current: Model, history: IfcEditHistory, event: IfcEditEvent | undefined): void {\n  if (event) {", "function showEdit(current: Model, history: IfcEditHistory, event: IfcEditEvent | undefined): void {\n  if (event) {\n    if (model === current) { acceptedEdits = true; editIdentity = {}; }")
s = once(s, "function showEditionEdit(current: Model, change: EditionChange): void {", "function showEditionEdit(current: Model, change: EditionChange): void {\n  if (model === current) { acceptedEdits = true; editIdentity = {}; }")
patch = difflib.unified_diff(before.splitlines(keepends=True), s.splitlines(keepends=True), fromfile="a/"+path, tofile="b/"+path)
(T / "ifc-replacement-guard.patch").write_text("".join(patch))
