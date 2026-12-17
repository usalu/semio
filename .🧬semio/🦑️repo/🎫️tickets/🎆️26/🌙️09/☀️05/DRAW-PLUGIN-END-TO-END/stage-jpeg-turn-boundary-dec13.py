from pathlib import Path
import difflib, hashlib
root = Path.cwd()
ticket = root / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"
source = root / "🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/📥️decode/🦀️.rs"
plane = source.with_name("📄️plane.rs")
out = ticket / "🗑️generated/jpeg-turn-boundary"
out.mkdir(parents=True, exist_ok=True)
original = source.read_text()
assert hashlib.sha256(original.encode()).hexdigest() == "988eb8079c33a3cf0b763a3a65a9c7b190f25b768699951eda929c8eb0dc2864"
anchor = "receipt.retained_capacity_bytes+=capacity;}"
assert original.count(anchor) == 1
modified = original.replace(anchor, "receipt.retained_capacity_bytes+=capacity;if matches!(self.phase,\"allocate\"|\"initialize\"){break;}}")
patch = "".join(difflib.unified_diff(original.splitlines(True), modified.splitlines(True), fromfile=str(source.relative_to(root)), tofile=str(source.relative_to(root))))
(ticket / "jpeg-turn-boundary-dec13.guarded.patch").write_text(patch)
test = (ticket / "jpeg-turn-boundary-test-dec13.rs").read_text().replace("EFFECT_PATH",str(root / "🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"))
test = test.replace("VECTOR_PATH",str(ticket / "jpeg-turn-boundary-vectors-dec13.csv"))
(out / "📄️plane.rs").write_text(plane.read_text())
profile = (ticket / "🗑️generated/jpeg-paged/live-jpeg-profile.rs").read_text()
prefix = profile[:profile.index("#[path = ")]
for name, text in [("old",original),("new",modified)]:
    (out / (name+".rs")).write_text(text+"\n#[cfg(test)] mod boundary_test { use super::*;\n"+test+"\n}\n")
    (out / (name+"-root.rs")).write_text(prefix+'#[path = "'+str(out / (name+".rs"))+'"] mod jpeg;\n')
    args = (ticket / "🗑️generated/jpeg-paged/live-jpeg-profile.rustc").read_text().splitlines()
    args[args.index("--crate-name")+1] = "jpeg_boundary_"+name
    idx = next(i for i,v in enumerate(args) if v.endswith("/live-jpeg-profile.rs"))
    args[idx] = str(out / (name+"-root.rs"))
    args[args.index("-o")+1] = str(out / (name+"-test"))
    args += ["--test"]
    if name == "old": args += ["--cfg", "old_schedule"]
    (out / (name+".args")).write_text("\n".join(args)+"\n")
print("staged", hashlib.sha256(modified.encode()).hexdigest())
