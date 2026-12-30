from pathlib import Path
import difflib,hashlib,json
T=Path(__file__).parent
pins=json.loads((T/"ifc-section-focus-pins.json").read_text())
path,digest=next(iter(pins.items()));before=Path(path).read_text()
if hashlib.sha256(before.encode()).hexdigest()!=digest:raise ValueError("app preimage changed")
def once(s,a,b):
 if s.count(a)!=1:raise ValueError(f"anchor count {s.count(a)}: {a}")
 return s.replace(a,b,1)
s=once(before,'import type { SectionPlane } from "./section.ts";','import { clipSectionTriangle, type SectionPlane } from "./section.ts";')
core=(T/"ifc-section-focus-core.ts").read_text();core=core[core.index("export async function sectionSelectionBounds"):].replace("export async", "async",1)
offset=(T/"ifc-section-focus-offset.ts").read_text().replace("export function", "function", 1)
s=once(s,"function updateSectionStatus(): void {",offset+"\nfunction updateSectionStatus(): void {")
s=once(s,"  const value = Number(sectionOffset.value);","  const value = sectionFocusOffset(Number(sectionOffset.value), Number(sectionOffset.min), Number(sectionOffset.max));")
s=once(s,'offset: Number(sectionOffset.value)','offset: sectionFocusOffset(Number(sectionOffset.value), Number(sectionOffset.min), Number(sectionOffset.max))')
a=s.index("function selectionBounds(current: Model, id: string): MeshBounds | undefined {");b=s.index("\n}\n",a)+2
if a<0 or b<a:raise ValueError("selection bounds anchor")
s=s[:a]+core+"\n"+(T/"ifc-section-focus-runtime.ts").read_text()+s[b:]
s=once(s,"  focusSelection.disabled = locked || opening || !model || !selectionBounds(model, entity.value);","  focusSelection.disabled = locked || opening || !model || !selectionBounds(model, entity.value);\n  updateSectionFocusLabel();")
patch=difflib.unified_diff(before.splitlines(keepends=True),s.splitlines(keepends=True),fromfile="a/"+path,tofile="b/"+path)
(T/"ifc-section-focus.patch").write_text("".join(patch))
