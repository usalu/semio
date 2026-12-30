#!/usr/bin/env python3
"""🧺️ Follow-up of refused-turn-effects-fix.py: every host call (command, timer, progress drain, job completion, extension answer,
document port, refresh) hands the kept effects to one actor sink, and a tool run start refused because the run is already live is
no notice for the person. `refused-turn-effects-routes.py <tree>...` (no argument: live, release27, import27)."""
import json, re, sys
from pathlib import Path

HOME = Path.home()
TREES = [HOME / ".l/3f08/release27", HOME / ".l/3f08/import27", HOME / "Documents/semio"]
E = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements"
TYPED = f"{E}/🔌️PluginRuntime/📬️typed-result/🟦️.ts"
DRIVE = f"{E}/🔌️PluginRuntime/🚚️handle-turn-drive/🟦️.ts"
LOADER = f"{E}/🔌️PluginRuntime/🧩️module-loader/🟦️.ts"
SETTLE = f"{E}/🏛️ShellHost/🏁️operation-settle/🟦️.ts"
PROGRAM = f"{E}/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts"
LAW = f"{E}/🔌️PluginRuntime/📬️typed-result/refused-turn-routes.test.ts"
RUN_LAW = f"{E}/🏛️ShellHost/🏁️operation-settle/🧪️tests/🔁️redundant-run-start/🟦️.test.ts"
RUN_CASES = f"{E}/🏛️ShellHost/🏁️operation-settle/🧪️tests/🔁️redundant-run-start/🔣️.json"


def once(text, old, new, label):
    if new in text:
        return text
    if text.count(old) != 1:
        sys.exit(f"anchor {label}: found {text.count(old)} times")
    return text.replace(old, new, 1)


def typed(text):
    text = once(text, "  private closed = false;\n", "  private closed = false;\n  routeRefusedEffects: ((effects: readonly WireVariant[]) => void) | undefined;\n", "typed.sink")
    return once(text, """    if (fault !== null) throw keepRefusedTurnEffectsV1(typedOperationFaultError(fault), (value as { readonly effects?: readonly WireVariant[] } | null | undefined)?.effects ?? []);
    return value;
  } finally {
""", """    if (fault !== null) throw keepRefusedTurnEffectsV1(typedOperationFaultError(fault), (value as { readonly effects?: readonly WireVariant[] } | null | undefined)?.effects ?? []);
    return value;
  } catch (error) {
    const route = router.routeRefusedEffects, kept = route ? takeRefusedTurnEffectsV1(error) : [];
    if (kept.length > 0) {
      try { route!(kept); }
      catch (failure) { console.error("refused-turn effects were not routed", failure); }
    }
    throw error;
  } finally {
""", "typed.route")


def drive(text):
    block = re.compile(r"\n      const kept = takeRefusedTurnEffectsV1\(error\);\n      if \(kept\.length > 0\) \{\n        try \{[^\n]*\n        catch \(failure\) \{[^\n]*\n      \}")
    return block.sub("", text).replace("takeRefusedTurnEffectsV1, ", "")


def loader(text):
    if "typedOperationRouterForActor" not in text:
        text, count = re.subn(r'(import \{ (?:operationTerminalFanouts, )?)(withTypedOperationCall \} from "../📬️typed-result/🟦️.ts";)', r"\1typedOperationRouterForActor, \2", text)
        if count != 1:
            sys.exit(f"anchor loader.import: found {count} times")
    head = "        await withTypedOperationCall(actorId, `open#${instanceId}`, async (call) => {\n"
    return once(text, head, """        typedOperationRouterForActor(actorId).routeRefusedEffects = (kept) => {
          const port = documentBindings.get(instanceId)?.port.acquireTurn();
          try { jobs.publishBackgroundTurn(instanceId, kept.filter((effect) => effect.tag !== "respond"), port ?? undefined, "job-completion", false, shardClient.captureActorActivation(actorId)); }
          finally { port?.release(); }
        };
""" + head, "loader.sink")


def settle(text):
    return once(text, """export function backgroundWorkOvertakenV1(code: string): boolean {
  return code === "interactive-job.stale";
}
""", """export function backgroundWorkOvertakenV1(code: string): boolean {
  return code === "interactive-job.stale";
}

/** 🔁️ A start refused because its run is already live changes nothing: the live run goes on, so the person is not told. */
export function redundantRunStartV1(action: string, code: string): boolean {
  return action === "toolRunStart" && code === "toolRun.busy";
}
""", "settle.predicate")


def program(text):
    if "redundantRunStartV1" in text:
        return text
    text, count = re.subn(r"(\n      if \(appNotice !== null && )(input(?:Origin|Action)NotifiesV1\(inputOrigin[^)]*\))(\) core\.showTransientNotice)", r"\1!redundantRunStartV1(action.action, appNotice.code) && \2\3", text)
    if count != 1:
        sys.exit(f"anchor program.inner: found {count} times")
    text, count = re.subn(r"\n    \} else if \(appNotice !== null\) \{\n      if \((input(?:Origin|Action)NotifiesV1\(entry\.provenance\.origin[^)]*\))\) core", r"\n    } else if (appNotice !== null) {\n      if (!redundantRunStartV1(action.action, appNotice.code) && \1) core", text)
    if count != 1:
        sys.exit(f"anchor program.outer: found {count} times")
    lines = text.split("\n")
    at = [i for i, line in enumerate(lines) if line.startswith("import {") and "🧵️tasks" in line]
    if len(at) != 1:
        sys.exit(f"anchor program.import: found {len(at)} times")
    lines.insert(at[0], 'import { redundantRunStartV1 } from "../../../🏁️operation-settle/🟦️.ts";')
    return "\n".join(lines)


CASES = [
    {"action": "toolRunStart", "code": "toolRun.busy", "silent": True},
    {"action": "toolRunStart", "code": "toolRun.stale", "silent": False},
    {"action": "toolRunStart", "code": "interactive-job.stale", "silent": False},
    {"action": "setSlider", "code": "toolRun.busy", "silent": False},
]

RUN_TEXT = '''/** 🔁️ LAW: only a start of a run that is already live is refused without a notice. Corpus `🔣️.json`. */
import { expect, test } from "bun:test";
import { redundantRunStartV1 } from "../../🟦️.ts";
import cases from "./🔣️.json";

test("only a second start of a live run is silent", () => {
  for (const row of cases) expect([row.action, row.code, redundantRunStartV1(row.action, row.code)]).toEqual([row.action, row.code, row.silent]);
});
'''

LAW_TEXT = '''/** 🧺️ LAW: whatever host call owns the refused operation, the effects it kept reach the actor's sink once, in order, and the
 * refusal still reaches the caller. Corpus `🧪️tests/🧫️fixtures/🛟️refused-turn-effects.json`. */
import { describe, expect, test } from "bun:test";
import { Buffer } from "node:buffer";
import fixture from "./🧪️tests/🧫️fixtures/🛟️refused-turn-effects.json";
import { consumeTypedOperationEffects, typedOperationRouterForActor, withTypedOperationCall } from "./🟦️.ts";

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
const actions = (effects: readonly { readonly val?: unknown }[]) => effects.map((effect) => (effect.val as { readonly action: string }).action);

describe("every host call routes the kept effects", () => {
  for (const label of ["command", "timer", "operation-drain", "job-completion", "extension-completion"])
    for (const row of fixture.cases)
      test(`${label} ${row.id}`, async () => {
        const actorId = `${label}:${row.id}`;
        const routed: string[][] = [];
        typedOperationRouterForActor(actorId).routeRefusedEffects = (effects) => void routed.push(actions(effects));
        const outcome = await withTypedOperationCall(actorId, `${label}#1`, async (outer) =>
          withTypedOperationCall(actorId, `${label}#2`, async () => consumeTypedOperationEffects([...row.before.map(dispatch), refusal(), ...row.after.map(dispatch)] as never, outer)),
        ).then(() => null, (error: { readonly fault: { readonly code: string } }) => error.fault.code);
        expect(outcome).toBe(fixture.fault.code);
        expect(routed).toEqual(row.kept.length ? [row.kept] : []);
      });

  test("a sink that fails does not replace the refusal", async () => {
    typedOperationRouterForActor("failing").routeRefusedEffects = () => { throw new Error("sink"); };
    const original = console.error;
    console.error = () => {};
    try {
      await expect(withTypedOperationCall("failing", "command#1", async (call) => consumeTypedOperationEffects([refusal(), dispatch("flowEvalTick")] as never, call))).rejects.toMatchObject({ fault: { code: fixture.fault.code } });
    } finally {
      console.error = original;
    }
  });
});
'''


def main():
    trees = [Path(a) for a in sys.argv[1:]] or TREES
    for tree in trees:
        if str(tree).startswith(str(HOME / ".l/3f08/c")):
            sys.exit("sealed captures are read only")
        outputs = {path: edit((tree / path).read_text()) for path, edit in ((TYPED, typed), (DRIVE, drive), (LOADER, loader), (SETTLE, settle), (PROGRAM, program))}
        outputs[LAW] = LAW_TEXT
        outputs[RUN_LAW] = RUN_TEXT
        outputs[RUN_CASES] = json.dumps(CASES, indent=2) + "\n"
        for path, text in outputs.items():
            target = tree / path
            if target.exists() and target.read_text() == text:
                continue
            print(f"{tree.name}: wrote {path.split('🧱️elements/')[1]}")
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(text)


main()
