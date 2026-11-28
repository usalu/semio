"""🩹 Browser side of `pure.report-fault`: the shim throws the typed fault, the bridge poisons the instance with it, the worker and
the shard client carry it to `onActorTrap`, so a probe fails at once with code, export, event and location.

Usage: python3 -I browser-report-fault.py <stage tree root>
"""
import sys
from pathlib import Path

ROOT = Path(sys.argv[1]) / "🧰️framework"
PLUGIN = "🛍️products/💻️os/🔨️modules/🔌️plugin"

def patch(relative, *pairs):
    path = ROOT / relative
    text = path.read_text(encoding="utf-8")
    for old, new in pairs:
        assert text.count(old) == 1, (relative, old[:90])
        text = text.replace(old, new)
    path.write_text(text, encoding="utf-8")

shim = f"{PLUGIN}/🌐️browser-bundle/🏗️materialization/🪢️host-shim-source/🟦️.ts"
text = (ROOT / shim).read_text(encoding="utf-8")
first_doc = text.index("/**", text.index("*/") + 2)
(ROOT / shim).write_text(text[:first_doc] + 'import { guestFaultError } from "../../../🧬️schema/🩹️guest-fault/🟦️.ts";\n\n' + text[first_doc:], encoding="utf-8")
patch(shim,
    ('''export function createActorHost(actorId, activationGeneration) {
''', '''const guestFaultError = ${guestFaultError.toString()};

export function createActorHost(actorId, activationGeneration) {
'''),
    ('''  function __takeActorFault() { const fault = actorFault; actorFault = undefined; return fault; }
''', '''  function __takeActorFault() { const fault = actorFault; actorFault = undefined; return fault; }
  let guestFault;
  function reportFault(bytes) { const error = guestFaultError(bytes); guestFault = error; throw error; }
  function __guestFault() { return guestFault; }
'''),
    ("log, __takeActorFault, nowMs, traceSpa", "log, __takeActorFault, reportFault, __guestFault, nowMs, traceSpa"))

patch(f"{PLUGIN}/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts",
    ('''    const work = sourceTail.then(async () => {
      const refusal = nativeRefusalError(originalSource.nativeRefusal, refusalDetail);''', '''    const work = sourceTail.then(async () => {
      const guestFault = hostShim.__guestFault();
      if (guestFault !== undefined) throw guestFault;
      const refusal = nativeRefusalError(originalSource.nativeRefusal, refusalDetail);'''))

patch(f"{PLUGIN}/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🥾️worker-bootstrap-and-faults/🟦️.ts",
    ('''    lineno: event && typeof event.lineno === "number" ? event.lineno : undefined,
  });''', '''    lineno: event && typeof event.lineno === "number" ? event.lineno : undefined,
    fault: reason && typeof reason === "object" && reason.fault && typeof reason.fault.code === "string" ? reason.fault : undefined,
  });'''))

host = f"{PLUGIN}/🌐️browser-bundle/🌐️host/🟦️.ts"
text = (ROOT / host).read_text(encoding="utf-8")
(ROOT / host).write_text('import { guestFaultError } from "../../🧬️schema/🩹️guest-fault/🟦️.ts";\n' + text if not text.startswith("/**") else text[: text.index("*/") + 3] + 'import { guestFaultError } from "../../🧬️schema/🩹️guest-fault/🟦️.ts";\n' + text[text.index("*/") + 3 :], encoding="utf-8")
patch(host, ('actorExecutionClockUs() { check(); return undefined; }, traceSpan(name: string) { check(); port.traceSpan(name); } });', 'actorExecutionClockUs() { check(); return undefined; }, traceSpan(name: string) { check(); port.traceSpan(name); }, reportFault(fault: Uint8Array): never { throw guestFaultError(fault); } });'))

client = "🔨️modules/🎭️actor/📮️shard-client"
patch(f"{client}/📨️messages/🟦️.ts", ('''  | { readonly kind: "worker-fault"; readonly source: string; readonly phase: string; readonly actorId: string | null; readonly moduleUrl: string | null; readonly message: string; readonly stack?: string; readonly filename?: string; readonly lineno?: number }''', '''  | { readonly kind: "worker-fault"; readonly source: string; readonly phase: string; readonly actorId: string | null; readonly moduleUrl: string | null; readonly message: string; readonly stack?: string; readonly filename?: string; readonly lineno?: number; readonly fault?: ShardReplyFault }'''))
patch(f"{client}/💓️heartbeat/🟦️.ts",
    ('''export function formatShardWorkerFault(shardIndex: number, fault: { readonly source: string; readonly phase: string; readonly actorId: string | null; readonly moduleUrl: string | null; readonly message: string; readonly filename?: string; readonly lineno?: number }): string {''', '''export function formatShardWorkerFault(shardIndex: number, fault: { readonly source: string; readonly phase: string; readonly actorId: string | null; readonly moduleUrl: string | null; readonly message: string; readonly filename?: string; readonly lineno?: number; readonly fault?: { readonly code: string } }): string {'''),
    ('''  return `shard ${shardIndex} worker fault [${fault.source}/${fault.phase}]${actor}${module}: ${fault.message}${where}`;''', '''  const typed = fault.fault ? ` {${fault.fault.code}}` : "";
  return `shard ${shardIndex} worker fault [${fault.source}/${fault.phase}]${typed}${actor}${module}: ${fault.message}${where}`;'''))

patch(f"{client}/⚙️options/🟦️.ts", ("  readonly onActorTrap?: (actorId: string, message: string) => void;", "  readonly onActorTrap?: (actorId: string, message: string, fault?: ShardReplyFault) => void;"))
text = (ROOT / f"{client}/⚙️options/🟦️.ts").read_text(encoding="utf-8")
if "ShardReplyFault" not in text.split("readonly onActorTrap")[0]:
    first_import = text.index("import ")
    text = text[:first_import] + 'import type { ShardReplyFault } from "../📨️messages/🟦️.ts";\n' + text[first_import:]
    (ROOT / f"{client}/⚙️options/🟦️.ts").write_text(text, encoding="utf-8")

patch(f"{client}/📬️request-transport/🟦️.ts", ('''      this.state.onActorTrap?.(message.actorId ?? "*", detail);''', '''      this.state.onActorTrap?.(message.actorId ?? "*", detail, message.fault);'''))
print("patched")
