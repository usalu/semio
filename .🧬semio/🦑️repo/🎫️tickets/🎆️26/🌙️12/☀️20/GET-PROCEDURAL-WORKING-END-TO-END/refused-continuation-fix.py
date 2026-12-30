#!/usr/bin/env python3
"""🧷️ A rejection that arrives in a continuation turn keeps the earlier turns' effects even when the continuation carried none."""
import sys
from pathlib import Path

HOME = Path.home()
TREES = [HOME / ".l/3f08/release27", HOME / ".l/3f08/import27", HOME / "Documents/semio"]
BASE = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime"
SETTLE = f"{BASE}/🔁️turn-settle/🟦️.ts"
LAW = f"{BASE}/🔁️turn-settle/refused-continuation.test.ts"

LAW_TEXT = '''/** 🧷️ LAW: a rejection read in a continuation turn keeps the host effects of the turns already crossed. */
import { expect, test } from "bun:test";
import { Buffer } from "node:buffer";
import fixture from "../📬️typed-result/🧪️tests/🧫️fixtures/🛟️refused-turn-effects.json";
import { takeRefusedTurnEffectsV1, TypedOperationRouter } from "../📬️typed-result/🟦️.ts";
import { settleAcknowledgedPluginTurns } from "./🟦️.ts";

const idle = { uiPatches: [], effects: [], status: { tag: "idle" }, nextWake: null };

function rejection() {
  const body = Buffer.alloc(30);
  body.writeUInt32LE(fixture.receiver, 0);
  body.writeBigUInt64LE(BigInt(fixture.operation), 4);
  body.writeBigUInt64LE(1n, 12);
  body[24] = 1;
  body[25] = fixture.faultLane;
  const payload = Buffer.from(JSON.stringify(fixture.fault));
  body.writeUInt32LE(payload.length, 26);
  return { tag: "send-message", val: { target: { tag: "shell", val: String(fixture.receiver) }, payload: Array.from(Buffer.concat([Buffer.from("semio.typed-operation-page.v1\\0"), body, payload])) } };
}

for (const row of fixture.cases)
  test(`continuation rejection ${row.id}`, async () => {
    const call = new TypedOperationRouter(() => {}, () => {}, () => false).open("fixture");
    const crossed = [...row.before, ...row.after].map((action) => ({ tag: "dispatch-action", val: { action } }));
    let crossings = 0;
    const activation = { actorId: `continuation-${row.id}`, assertActive() {}, turn: async () => (crossings++ === 0 ? { ...idle, effects: [rejection()] } : idle) };
    const thrown = await settleAcknowledgedPluginTurns(activation.actorId, [{ ...idle, effects: crossed }] as never, [{ kind: "message", payload: { source: { tag: "shell", val: 1 }, payload: [] } }] as never, undefined, activation as never, call).then(() => undefined, (error: unknown) => error);
    expect((thrown as { readonly fault: { readonly code: string } }).fault.code).toBe(fixture.fault.code);
    expect(takeRefusedTurnEffectsV1(thrown).map((effect) => (effect.val as { readonly action: string }).action)).toEqual(row.kept);
  });
'''


def once(text, old, new, label):
    if new in text:
        return text
    if text.count(old) != 1:
        sys.exit(f"anchor {label}: found {text.count(old)} times")
    return text.replace(old, new, 1)


def main():
    law_only = "--law-only" in sys.argv
    check = "--check" in sys.argv
    for tree in [Path(a) for a in sys.argv[1:] if not a.startswith("--")] or TREES:
        outputs = {LAW: LAW_TEXT}
        if not law_only:
            text = once((tree / SETTLE).read_text(), "    if (kept.length === 0) throw error;\n", "    if (!isTypedOperationFault(error)) throw error;\n", "settle.condition")
            if "isTypedOperationFault," not in text:
                text = once(text, "consumeTypedOperationEffects, keepRefusedTurnEffectsV1, ", "consumeTypedOperationEffects, isTypedOperationFault, keepRefusedTurnEffectsV1, ", "settle.import")
            outputs[SETTLE] = text
        for path, new in outputs.items():
            target = tree / path
            if target.exists() and target.read_text() == new:
                continue
            print(f"{tree.name}: {'would write' if check else 'wrote'} {path.split('🔌️PluginRuntime/')[1]}")
            if not check:
                if str(tree).startswith(str(HOME / ".l/3f08/c")):
                    sys.exit("sealed captures are read only")
                target.write_text(new)


main()
