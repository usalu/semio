#!/usr/bin/env python3
"""🛟️ A refused operation keeps the host effects the other operations' turns carried (all trees, exact anchors)."""
import json, sys
from pathlib import Path

HOME = Path.home()
TREES = [HOME / ".l/3f08/release27", HOME / ".l/3f08/import27", HOME / "Documents/semio"]
BASE = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime"
TYPED = f"{BASE}/📬️typed-result/🟦️.ts"
SETTLE = f"{BASE}/🔁️turn-settle/🟦️.ts"
DRIVE = f"{BASE}/🚚️handle-turn-drive/🟦️.ts"
LAW = f"{BASE}/📬️typed-result/refused-turn-effects.test.ts"
FIXTURE = f"{BASE}/📬️typed-result/🧪️tests/🧫️fixtures/🛟️refused-turn-effects.json"


def once(text, old, new, label):
    if new in text:
        return text
    if text.count(old) != 1:
        sys.exit(f"anchor {label}: found {text.count(old)} times")
    return text.replace(old, new, 1)


def typed(text):
    text = once(text, "export async function withTypedOperationCall<T>(", '''const refusedTurnEffects = new WeakMap<Error, readonly WireVariant[]>();

/** 🛟️ Keeps on a refusal the host effects its turns carried: they belong to other operations too and still have to run. */
export function keepRefusedTurnEffectsV1<E extends Error>(error: E, effects: readonly WireVariant[]): E {
  if (effects.length > 0) refusedTurnEffects.set(error, [...effects, ...(refusedTurnEffects.get(error) ?? [])]);
  return error;
}

/** 🛟️ Hands the effects kept on a refusal to their one router. */
export function takeRefusedTurnEffectsV1(error: unknown): readonly WireVariant[] {
  if (!(error instanceof Error)) return [];
  const effects = refusedTurnEffects.get(error) ?? [];
  refusedTurnEffects.delete(error);
  return effects;
}

export async function withTypedOperationCall<T>(''', "typed.keep")
    text = once(text, "    if (fault !== null) throw typedOperationFaultError(fault);\n", "    if (fault !== null) throw keepRefusedTurnEffectsV1(typedOperationFaultError(fault), (value as { readonly effects?: readonly WireVariant[] } | null | undefined)?.effects ?? []);\n", "typed.parked")
    if "  if (ownedFault) throw ownedFault;\n" in text or "throw keepRefusedTurnEffectsV1(ownedFault, consumed);" in text:
        return once(text, "  if (ownedFault) throw ownedFault;\n", "  if (ownedFault) throw keepRefusedTurnEffectsV1(ownedFault, consumed);\n", "typed.owned")
    text = once(text, "      if (!call || call.fault(page.token, message)) throw typedOperationFaultError(message);\n", "      if (!call) throw typedOperationFaultError(message);\n      if (call.fault(page.token, message)) ownedFault ??= typedOperationFaultError(message);\n", "typed.fault")
    text = once(text, "  let terminalOutput: unknown = undefined;\n  for (const effect of effects) {\n", "  let terminalOutput: unknown = undefined;\n  let ownedFault: TypedOperationFaultError | undefined;\n  for (const effect of effects) {\n", "typed.declare")
    return once(text, "  if (terminalOutput !== undefined) {\n    consumed.push(", "  if (ownedFault) throw keepRefusedTurnEffectsV1(ownedFault, consumed);\n  if (terminalOutput !== undefined) {\n    consumed.push(", "typed.throw")


def settle(text):
    if "keepRefusedTurnEffectsV1" in text:
        return text
    lines = text.split("\n")
    imports = [i for i, line in enumerate(lines) if line.startswith("import {") and "consumeTypedOperationEffects" in line]
    if len(imports) != 1:
        sys.exit(f"anchor settle.import: found {len(imports)} times")
    lines[imports[0]] = lines[imports[0]].replace("consumeTypedOperationEffects", "consumeTypedOperationEffects, keepRefusedTurnEffectsV1, takeRefusedTurnEffectsV1, typedOperationResult as refusedTurnPage", 1)
    text = "\n".join(lines)
    head = '  const continued = await settlePluginTurn(actorId, initial, "Interactive", new Set(), (turn) => turn === initial ? acknowledgements : acceptPatches?.(turn) ?? [], false, activation, call);\n'
    return once(text, head, head[:-2] + """.catch((error: unknown) => {
    const kept = takeRefusedTurnEffectsV1(error);
    if (kept.length === 0) throw error;
    throw keepRefusedTurnEffectsV1(error as Error, [...results.flatMap((turn) => turn.effects).filter((effect) => !refusedTurnPage(effect)), ...kept]);
  });
""", "settle.continued")


def drive(text):
    if "takeRefusedTurnEffectsV1(error)" in text:
        return text
    text = once(text, "consumeTypedOperationEffects, ", "consumeTypedOperationEffects, takeRefusedTurnEffectsV1, ", "drive.import")
    old = """    } catch (error) {
      turnOutcomes.push({ instanceId, error });
    } finally {
      documentTurn.port?.release();
      if (exportTiming) {"""
    new = """    } catch (error) {
      turnOutcomes.push({ instanceId, error });
      const kept = takeRefusedTurnEffectsV1(error);
      if (kept.length > 0) {
        try { jobs.publishBackgroundTurn(instanceId, kept, documentTurn.port ?? undefined, "job-completion", false, shardClient.captureActorActivation(requireActorId(instanceId))); }
        catch (failure) { console.error("refused-turn effects were not routed", failure); }
      }
    } finally {
      documentTurn.port?.release();
      if (exportTiming) {"""
    return once(text, old, new, "drive.command")


CASES = {
    "receiver": 7,
    "operation": "21",
    "faultLane": 11,
    "fault": {"code": "toolRun.busy", "message": "a run is already live"},
    "cases": [
        {"id": "dispatch-after-refusal", "before": [], "after": ["flowEvalTick"], "kept": ["flowEvalTick"]},
        {"id": "dispatch-around-refusal", "before": ["flowEvalTick"], "after": ["toolRunStart"], "kept": ["flowEvalTick", "toolRunStart"]},
        {"id": "refusal-alone", "before": [], "after": [], "kept": []},
    ],
}

LAW_TEXT = '''import { describe, expect, test } from "bun:test";
import { Buffer } from "node:buffer";
import fixture from "./🧪️tests/🧫️fixtures/🛟️refused-turn-effects.json";
import { consumeTypedOperationEffects, takeRefusedTurnEffectsV1, TypedOperationRouter } from "./🟦️.ts";

function refusal() {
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

const dispatch = (action: string) => ({ tag: "dispatch-action", val: { action } });

describe("a refused operation keeps the host effects of the other operations", () => {
  for (const row of fixture.cases) {
    test(row.id, () => {
      const call = new TypedOperationRouter(() => {}, () => {}, () => false).open("fixture");
      let thrown: unknown;
      try { consumeTypedOperationEffects([...row.before.map(dispatch), refusal(), ...row.after.map(dispatch)] as never, call); } catch (error) { thrown = error; }
      expect((thrown as { readonly fault: { readonly code: string } }).fault.code).toBe(fixture.fault.code);
      expect(takeRefusedTurnEffectsV1(thrown).map((effect) => (effect.val as { readonly action: string }).action)).toEqual(row.kept);
      expect(takeRefusedTurnEffectsV1(thrown)).toEqual([]);
    });
  }
});
'''


def main():
    check = "--check" in sys.argv
    trees = [Path(a) for a in sys.argv[1:] if a != "--check"] or TREES
    for tree in trees:
        outputs = {path: edit((tree / path).read_text()) for path, edit in ((TYPED, typed), (SETTLE, settle), (DRIVE, drive))}
        outputs[FIXTURE] = json.dumps(CASES, indent=2, ensure_ascii=False) + "\n"
        outputs[LAW] = LAW_TEXT
        for path, text in outputs.items():
            target = tree / path
            if target.exists() and target.read_text() == text:
                continue
            print(f"{tree.name}: {'would write' if check else 'wrote'} {path.split('🔌️PluginRuntime/')[1]}")
            if not check:
                if str(tree).startswith(str(HOME / ".l/3f08/c")):
                    sys.exit("sealed captures are read only")
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_text(text)


main()
