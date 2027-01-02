from pathlib import Path
import difflib,hashlib
t=Path(__file__).parent
path=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts")
before=path.read_text()
after=before
replacements=[
 ('  const confirmed = async (signal?: AbortSignal): Promise<boolean> => {','  let writing: Promise<void> | null = null;\n  const confirmed = async (signal?: AbortSignal): Promise<boolean> => {'),
 ('    await ports.store().catch((error: unknown) => console.error("[os-shell] the document could not be stored before another takes its place", error));','''    writing ??= Promise.resolve().then(() => ports.store())
      .catch((error: unknown) => console.error("[os-shell] the document could not be stored before another takes its place", error))
      .finally(() => { writing = null; });'''),
 ('atRisk: async () => !(await confirmed())','atRisk: async (signal?: AbortSignal) => !(await confirmed(signal))'),
 ('atRisk(): Promise<boolean>; save(signal?', 'atRisk(signal?: AbortSignal): Promise<boolean>; save(signal?'),
 ('try { atRisk = await target.atRisk(); } catch {}','try { atRisk = await target.atRisk(signal); } catch {}'),
]
for old,new in replacements:
 assert after.count(old)==1,old
 after=after.replace(old,new)
out=t/'🗑️generated'/'supersede'
out.mkdir(parents=True,exist_ok=True)
(out/'scope.ts').write_text(after)
delta=''.join(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile='a/'+str(path),tofile='b/'+str(path)))
(out/'change.patch').write_text(delta)
print('preimage',hashlib.sha256(before.encode()).hexdigest(),'patch',hashlib.sha256(delta.encode()).hexdigest())
