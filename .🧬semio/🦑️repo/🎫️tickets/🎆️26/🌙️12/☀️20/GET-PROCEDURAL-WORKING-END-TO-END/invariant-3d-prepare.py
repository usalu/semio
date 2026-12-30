"""🧪️ Clones the trial site and patches the copy's shard worker to log every message, stack and guest trace: `invariant-3d-prepare.py <site> <copy>`."""
import subprocess, sys

source, copy = sys.argv[1], sys.argv[2]
subprocess.run(["cp", "-cR", source, copy], check=True)
worker = "🔌️plugin-modules/🧵️shard/🟨️shard-worker.js"
text = open(f"{copy}/{worker}").read()
pre = '''
const __show = (v, depth = 0) => {
  if (typeof v === "bigint") return v.toString() + "n";
  if (v instanceof ArrayBuffer) v = new Uint8Array(v);
  if (ArrayBuffer.isView(v) || (Array.isArray(v) && v.length > 16 && v.every((n) => typeof n === "number"))) { let t = ""; for (let i = 0; i < Math.min(v.length, 6000); i++) t += Number(v[i]) >= 32 && Number(v[i]) < 127 ? String.fromCharCode(Number(v[i])) : "."; return "<" + v.length + "B " + t.replace(/\\.{2,}/g, ".").slice(0, 700) + ">"; }
  if (typeof v === "string") return JSON.stringify(v.slice(0, 400));
  if (v === null || typeof v !== "object") return String(v);
  if (depth > 6) return "~";
  if (Array.isArray(v)) return "[" + v.slice(0, 12).map((i) => __show(i, depth + 1)).join(",") + (v.length > 12 ? ",~" + v.length : "") + "]";
  return "{" + Object.entries(v).filter(([k, i]) => i !== undefined && !["retainedReceipt", "originalAdmission", "budget", "viewState", "beat", "coreModules", "component", "sab", "module"].includes(k)).map(([k, i]) => k + ":" + __show(i, depth + 1)).join(",") + "}";
};
const __log = (tag, v) => console.warn("[trace " + tag + "] " + __show(v).slice(0, 3000));
const __post = self.postMessage.bind(self);
self.postMessage = (m, ...rest) => { if (m && !["heartbeat", "core-module", "original-turn-receipt"].includes(m.kind)) __log("out", { ...m, stack: undefined, timings: m.timings && { status: m.timings.status, patches: m.timings.patches, drivePolls: m.timings.drivePolls, driveStopped: m.timings.driveStopped } }); if (m && m.stack) console.warn("[stack] " + m.stack); return __post(m, ...rest); };
self.addEventListener("message", (e) => { const m = e.data ?? {}; if (m.kind === "activate") m.guestTrace = true; if (m.kind !== "wakeTurn") __log("in", { ...m, assets: m.assets && m.assets.length }); });
'''
anchor = "Error.stackTraceLimit = 200;\n"
assert anchor in text
open(f"{copy}/{worker}", "w").write(text.replace(anchor, anchor + pre, 1))
size = len(open(f"{source}/{worker}", "rb").read()), len(open(f"{copy}/{worker}", "rb").read())
manifest = open(f"{copy}/🔣️site.json").read()
assert str(size[0]) in manifest
open(f"{copy}/🔣️site.json", "w").write(manifest.replace(str(size[0]), str(size[1])))
