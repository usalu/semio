"""🎟️ Keeps an operation that an earlier command started from being adopted by the command that happens to run when its first page arrives. Usage: operation-owner-fix.py <tree>; idempotent."""
import pathlib, sys
root = pathlib.Path(sys.argv[1]) / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime"
def swap(name, old, new):
    path = root / name
    text = path.read_text()
    if new in text: return
    if text.count(old) != 1: sys.exit(f"{name}: anchor found {text.count(old)} times")
    path.write_text(text.replace(old, new))
R = "📬️typed-result/🟦️.ts"
swap(R, "/** 🧭️ Per-instance owner ledger routing typed-operation result pages", '''/** 🎟️ How many started operations {@link startedOperations} remembers before it forgets the oldest. */
export const STARTED_OPERATION_CAPACITY = 256;
const startedOperations = new Set<string>();

/** 🎟️ Remembers that a command already answered with the handle of `operation`: its pages belong to whoever awaits that operation, never to a later command that observes them first. */
export function noteStartedOperationV1(receiver: number, operation: bigint): void {
  startedOperations.add(`${receiver}/${operation}`);
  if (startedOperations.size > STARTED_OPERATION_CAPACITY) startedOperations.delete(startedOperations.values().next().value!);
}

/** 🧭️ Per-instance owner ledger routing typed-operation result pages''')
swap(R, "if (token.sequence !== 0 || !call.adopts || !this.live.has(call)) return false;", "if (token.sequence !== 0 || !call.adopts || !this.live.has(call) || startedOperations.has(`${token.receiver}/${token.operation}`)) return false;")
F = "📥️invocation-frames/🟦️.ts"
swap(F, "() => invocationFromFrames(frames, leftover, invocationKind));", '''() => invocationFromFrames(frames, leftover, invocationKind));
    const started = (response.output as { readonly operationId?: unknown } | null)?.operationId;
    if (typeof started === "string" && /^(0|[1-9][0-9]{0,19})$/u.test(started)) noteStartedOperationV1(instanceId, BigInt(started));''')
text = (root / F).read_text()
if "noteStartedOperationV1 }" not in text and "noteStartedOperationV1," not in text:
    line = 'import { noteStartedOperationV1 } from "../📬️typed-result/🟦️.ts";\n'
    at = text.index("import ")
    (root / F).write_text(text[:at] + line + text[at:])
