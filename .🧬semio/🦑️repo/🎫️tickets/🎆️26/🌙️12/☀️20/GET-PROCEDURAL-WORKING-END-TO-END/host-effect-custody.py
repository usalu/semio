#!/usr/bin/env python3
"""🧳️ Replaces the refusal-by-refusal routing (refused-turn-effects-fix.py, refused-turn-effects-routes.py, refused-continuation-fix.py)
by one custody rule: a call holds every turn's host effects the moment the turn arrives; on every failing exit the ones not yet
published go to the actor's sink. `host-effect-custody.py <tree>...` (no argument: release27, import27, live)."""
import json, re, sys
from pathlib import Path

HOME = Path.home()
TREES = [HOME / ".l/3f08/release27", HOME / ".l/3f08/import27", HOME / "Documents/semio"]
E = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements"
P = f"{E}/🔌️PluginRuntime"
TYPED, SETTLE, DRIVE, LOADER = (f"{P}/{name}/🟦️.ts" for name in ("📬️typed-result", "🔁️turn-settle", "🚚️handle-turn-drive", "🧩️module-loader"))
FOLDER = f"{P}/📬️typed-result/🧪️tests/🧳️host-effect-custody"
OLD = [f"{P}/📬️typed-result/refused-turn-effects.test.ts", f"{P}/📬️typed-result/refused-turn-routes.test.ts", f"{P}/🔁️turn-settle/refused-continuation.test.ts",
       f"{P}/📬️typed-result/🧪️tests/🧫️fixtures/🛟️refused-turn-effects.json"]


def swap(text, old, new, label):
    if text.count(old) != 1:
        sys.exit(f"anchor {label}: found {text.count(old)} times")
    return text.replace(old, new, 1)


CUSTODY = '''const publishedHostEffects = new WeakSet<WireVariant>();

/** 🧳️ Marks host effects as handed to their one router, so the custody of a failing call does not hand them out again. */
export function markHostEffectsPublishedV1(effects: readonly WireVariant[]): void {
  for (const effect of effects) publishedHostEffects.add(effect);
}

'''


def typed(text):
    if "markHostEffectsPublishedV1" in text:
        return text
    text, count = re.subn(r"const refusedTurnEffects = new WeakMap[\s\S]*?(?=export async function withTypedOperationCall)", CUSTODY, text)
    if count != 1:
        sys.exit(f"anchor typed.block: found {count} times")
    text = swap(text, '''    if (fault !== null) throw keepRefusedTurnEffectsV1(typedOperationFaultError(fault), (value as { readonly effects?: readonly WireVariant[] } | null | undefined)?.effects ?? []);
''', "    if (fault !== null) throw typedOperationFaultError(fault);\n", "typed.parked")
    text, count = re.subn(r"  \} catch \(error\) \{\n    const route = router\.routeRefusedEffects[\s\S]*?\n    throw error;\n  \} finally \{\n", "  } catch (error) {\n    router.release(call);\n    throw error;\n  } finally {\n", text)
    if count != 1:
        sys.exit(f"anchor typed.catch: found {count} times")
    text = swap(text, "  routeRefusedEffects: ((effects: readonly WireVariant[]) => void) | undefined;\n", '''  releaseSink: ((effects: readonly WireVariant[]) => void) | undefined;
  /** 🧳️ Hands every held, unpublished host effect of `call` to the actor's sink, once, in the order the turns carried them. */
  release(call: TypedOperationCall): void {
    const kept = [...call.held].filter((effect) => !publishedHostEffects.has(effect));
    call.held.clear();
    if (kept.length === 0) return;
    markHostEffectsPublishedV1(kept);
    try {
      if (!this.releaseSink) throw new Error("no sink for this actor");
      this.releaseSink(kept);
    } catch (failure) { console.warn(`[os-shell] ${kept.length} host effect(s) of ${call.label} discarded: ${kept.map((effect) => effect.tag).join(", ")}`, failure); }
  }
''', "typed.sink")
    text = swap(text, "  accept(effects: readonly WireVariant[]): Promise<void> { return this.router.accept(this, effects); }\n", '''  readonly held = new Set<WireVariant>();
  /** 🧳️ Takes custody of one turn's host effects the moment the turn arrives; typed-operation pages are not host effects. */
  hold(effects: readonly WireVariant[]): void { for (const effect of effects) if (!typedOperationResult(effect)) this.held.add(effect); }
  accept(effects: readonly WireVariant[]): Promise<void> { this.hold(effects); return this.router.accept(this, effects); }
''', "typed.hold")
    return swap(text, "  if (ownedFault) throw keepRefusedTurnEffectsV1(ownedFault, consumed);\n", "  if (ownedFault) throw ownedFault;\n", "typed.throw")


def settle(text):
    if "keepRefusedTurnEffectsV1" not in text:
        return text
    text, count = re.subn(r"(await settlePluginTurn\(actorId, initial, [^\n]*?activation, call\))\.catch\(\(error: unknown\) => \{[\s\S]*?\n  \}\);\n", r"\1;\n", text)
    if count != 1:
        sys.exit(f"anchor settle.catch: found {count} times")
    for name in ("isTypedOperationFault, ", "keepRefusedTurnEffectsV1, ", "takeRefusedTurnEffectsV1, ", "typedOperationResult as refusedTurnPage, "):
        text = text.replace(name, "", 1)
    return text.replace(", typedOperationResult as refusedTurnPage", "").replace(", isTypedOperationFault }", " }")


def drive(text):
    if "markHostEffectsPublishedV1" in text:
        return text
    text = swap(text, "consumeTypedOperationEffects, ", "consumeTypedOperationEffects, markHostEffectsPublishedV1, ", "drive.import")
    head = 'route = "other", activation?:JobActivation): WireVariant[] => effects.filter(effect => {\n'
    text = swap(text, head, head + "    markHostEffectsPublishedV1([effect]);\n", "drive.published")
    text = swap(text, "          results.push(...accepted.turns);\n          acknowledgements = [", "          results.push(...accepted.turns);\n          call.hold([turn, ...accepted.turns].flatMap((carried) => carried.effects));\n          acknowledgements = [", "drive.command")
    return swap(text, "        results.push(...observations);\n", "        results.push(...observations);\n        call?.hold(observations.flatMap((carried) => carried.effects));\n", "drive.media")


def loader(text):
    if "releaseSink" in text:
        return text
    return swap(text, '''routeRefusedEffects = (kept) => {
          const port = documentBindings.get(instanceId)?.port.acquireTurn();
          try { jobs.publishBackgroundTurn(instanceId, kept.filter((effect) => effect.tag !== "respond"), port ?? undefined, "job-completion", false, shardClient.captureActorActivation(actorId)); }
          finally { port?.release(); }
        };''', '''releaseSink = (kept) => {
          const current = shardClient.captureActorActivation(actorId);
          current.assertActive();
          const port = documentBindings.get(instanceId)?.port.acquireTurn();
          try { jobs.publishBackgroundTurn(instanceId, kept.filter((effect) => effect.tag !== "respond"), port ?? undefined, "job-completion", false, current); }
          finally { port?.release(); }
          void jobs.flushReservedJobDrives();
        };''', "loader.sink")


CASES = {
    "receiver": 7,
    "operation": "21",
    "faultLane": 11,
    "turns": 3,
    "carriers": ["first", "middle", "last", "every"],
    "outcomes": [
        {"id": "refusal", "fault": {"code": "toolRun.busy", "message": "a run is already live"}},
        {"id": "stale", "fault": {"code": "interactive-job.stale", "message": "the document moved on"}},
        {"id": "parked-refusal", "fault": {"code": "toolRun.busy", "message": "a run is already live"}},
        {"id": "abort"},
        {"id": "timeout"},
        {"id": "caller-disposed"},
        {"id": "success"},
    ],
}

LAW_TEXT = '''/** 🧳️ LAW: whatever ends a call, each host effect its turns carried reaches a router exactly once and in order: the caller's on
 * success, the actor's sink otherwise. Corpus `🔣️.json`. */
import { describe, expect, test } from "bun:test";
import { Buffer } from "node:buffer";
import law from "./🔣️.json";
import { consumeTypedOperationEffects, markHostEffectsPublishedV1, typedOperationRouterForActor, withTypedOperationCall, type TypedOperationCall } from "../../🟦️.ts";
import { settleAcknowledgedPluginTurns } from "../../../🔁️turn-settle/🟦️.ts";

type Effect = { readonly tag: string; readonly val: unknown };

function faultPage(fault: object): Effect {
  const body = Buffer.alloc(30);
  body.writeUInt32LE(law.receiver, 0);
  body.writeBigUInt64LE(BigInt(law.operation), 4);
  body.writeBigUInt64LE(1n, 12);
  body[24] = 1;
  body[25] = law.faultLane;
  const payload = Buffer.from(JSON.stringify(fault));
  body.writeUInt32LE(payload.length, 26);
  return { tag: "send-message", val: { target: { tag: "shell", val: String(law.receiver) }, payload: Array.from(Buffer.concat([Buffer.from("semio.typed-operation-page.v1\\0"), body, payload])) } };
}

const dispatch = (action: string): Effect => ({ tag: "dispatch-action", val: { action } });
const actions = (effects: readonly Effect[]) => effects.map((effect) => (effect.val as { readonly action: string }).action);
const carried = (carrier: string) => Array.from({ length: law.turns }, (_, turn) => (carrier === "every" || ["first", "middle", "last"][turn] === carrier ? [dispatch(`tick-${turn}`)] : []));

describe("every exit of a call releases its held host effects once", () => {
  for (const outcome of law.outcomes)
    for (const carrier of law.carriers)
      test(`${outcome.id}, effects in the ${carrier} turn`, async () => {
        const actorId = `${outcome.id}:${carrier}`;
        const router = typedOperationRouterForActor(actorId);
        const routed: string[] = [];
        router.releaseSink = (effects) => void routed.push(...actions(effects as never));
        const turns = carried(carrier);
        const run = withTypedOperationCall(actorId, "command#1", async (call: TypedOperationCall) => {
          for (const effects of turns) await call.accept(effects as never);
          if (outcome.id === "abort") throw new DOMException("aborted", "AbortError");
          if (outcome.id === "timeout") throw new Error("plugin.command-ingress-stalled");
          if (outcome.id === "caller-disposed") router.close(call);
          if (outcome.id === "refusal" || outcome.id === "stale") consumeTypedOperationEffects([faultPage(outcome.fault!)] as never, call);
          if (outcome.id === "parked-refusal") (call.takeFault = () => JSON.stringify(outcome.fault));
          return { effects: turns.flat() };
        });
        const published = await run.then((value) => { markHostEffectsPublishedV1(value.effects as never); return actions(value.effects); }, () => [] as string[]);
        expect([...published, ...routed]).toEqual(actions(turns.flat()));
        expect(routed.length === 0 || outcome.id !== "success").toBe(true);
      });

  test("effects already published inside the call are not released again", async () => {
    const router = typedOperationRouterForActor("published");
    const routed: string[] = [];
    router.releaseSink = (effects) => void routed.push(...actions(effects as never));
    const first = dispatch("published"), second = dispatch("held");
    await withTypedOperationCall("published", "command#1", async (call) => {
      await call.accept([first, second] as never);
      markHostEffectsPublishedV1([first] as never);
      throw new Error("later step");
    }).catch(() => {});
    expect(routed).toEqual(["held"]);
  });

  test("a rejection read in a continuation turn that carries nothing keeps the earlier turns' effects", async () => {
    const actorId = "continuation";
    const routed: string[] = [];
    typedOperationRouterForActor(actorId).releaseSink = (effects) => void routed.push(...actions(effects as never));
    const idle = { uiPatches: [], effects: [], status: { tag: "idle" }, nextWake: null };
    let crossings = 0;
    const activation = { actorId, assertActive() {}, turn: async () => (crossings++ === 0 ? { ...idle, effects: [faultPage(law.outcomes[1]!.fault!)] } : idle) };
    await withTypedOperationCall(actorId, "command#1", async (call) => settleAcknowledgedPluginTurns(actorId, [{ ...idle, effects: [dispatch("tick")] }] as never, [{ kind: "message", payload: { source: { tag: "shell", val: 1 }, payload: [] } }] as never, undefined, activation as never, call)).catch(() => {});
    expect(routed).toEqual(["tick"]);
  });

  test("effects of turns that arrived outside a call are released once", () => {
    const router = typedOperationRouterForActor("arrived");
    const routed: string[] = [];
    router.releaseSink = (effects) => void routed.push(...actions(effects as never));
    const effects = [dispatch("tick"), faultPage(law.outcomes[0]!.fault!)];
    router.releaseEffects(effects as never, "ui-intake#1");
    router.releaseEffects(effects as never, "ui-intake#1");
    expect(routed).toEqual(["tick"]);
  });

  test("effects nobody can take are discarded with a log line", async () => {
    typedOperationRouterForActor("retired").releaseSink = () => { throw new Error("actor retired"); };
    const logged: unknown[] = [];
    const original = console.warn;
    console.warn = (message: unknown) => void logged.push(message);
    try {
      await expect(withTypedOperationCall("retired", "command#1", async (call) => { await call.accept([dispatch("tick")] as never); throw new Error("retired"); })).rejects.toThrow("retired");
    } finally {
      console.warn = original;
    }
    expect(String(logged[0])).toContain("1 host effect(s) of retired:command#1 discarded: dispatch-action");
  });
});
'''


INTAKE = f"{P}/🧺️handle-ui-intake/🟦️.ts"


def arrivals_typed(text):
    if "releaseEffects(" in text:
        return text
    text = swap(text, """  release(call: TypedOperationCall): void {
    const kept = [...call.held].filter((effect) => !publishedHostEffects.has(effect));
    call.held.clear();
    if (kept.length === 0) return;
""", """  release(call: TypedOperationCall): void {
    this.releaseEffects([...call.held], call.label);
    call.held.clear();
  }
  /** 🚚️ Hands the unpublished host effects among `effects` to the actor's sink, or names in the log what nobody can take. */
  releaseEffects(effects: readonly WireVariant[], owner: string): void {
    const kept = effects.filter((effect) => !publishedHostEffects.has(effect) && !typedOperationResult(effect));
    if (kept.length === 0) return;
""", "typed.effects")
    return swap(text, "host effect(s) of ${call.label} discarded", "host effect(s) of ${owner} discarded", "typed.owner")


def arrivals_drive(text):
    if "call.hold(turn.effects);" in text:
        return text
    text = swap(text, """          results.push(turn);
          const accepted = await acceptUiPatches(instanceId, turn);
          results.push(...accepted.turns);
          call.hold([turn, ...accepted.turns].flatMap((carried) => carried.effects));
""", """          results.push(turn);
          call.hold(turn.effects);
          const accepted = await acceptUiPatches(instanceId, turn);
          results.push(...accepted.turns);
          call.hold(accepted.turns.flatMap((carried) => carried.effects));
""", "drive.arrival")
    text = swap(text, """        const accepted = await acceptUiPatches(instanceId, turn);
        const observations = [turn, ...accepted.turns];
""", """        call?.hold(turn.effects);
        const accepted = await acceptUiPatches(instanceId, turn);
        const observations = [turn, ...accepted.turns];
""", "drive.media-arrival")
    return swap(text, "        const accepted=await acceptUiPatches(instanceId,delivered),observed=[delivered,...accepted.turns];\n", "        call.hold(delivered.effects);\n        const accepted=await acceptUiPatches(instanceId,delivered),observed=[delivered,...accepted.turns];\n", "drive.receipt-arrival")


def arrivals_natural(text):
    old = """        const accepted = await acceptUiPatches(instanceId, turn);
        const observed = [turn, ...accepted.turns];
"""
    if "call?.hold(observed.flatMap" in text:
        return text
    return swap(text, old, """        call?.hold(turn.effects);
        const accepted = await acceptUiPatches(instanceId, turn);
        const observed = [turn, ...accepted.turns];
        call?.hold(observed.flatMap((carried) => carried.effects));
""", "drive.natural-arrival")


def arrivals_intake(text):
    if "const arrived: WireTurnResult[]" in text:
        return text
    text = swap(text, """    return serializeInstanceUiIntake(instanceId, async () => ({
      acknowledgements: [],
      turns: await collectUiAcknowledgementTurnsV1(turn, PLUGIN_UI_CONTINUATION_LIMIT, next => installOwnedUiPatchTurn(instanceId, next)),
    }));
""", """    return serializeInstanceUiIntake(instanceId, async () => {
      const arrived: WireTurnResult[] = [];
      try {
        return { acknowledgements: [], turns: await collectUiAcknowledgementTurnsV1(turn, PLUGIN_UI_CONTINUATION_LIMIT, next => installOwnedUiPatchTurn(instanceId, next, arrived)) };
      } catch (error) {
        const actorId = scope.actorIdByInstance.get(instanceId);
        if (actorId !== undefined) typedOperationRouterForActor(actorId).releaseEffects(arrived.flatMap((carried) => carried.effects), `ui-intake#${instanceId}`);
        throw error;
      }
    });
""", "intake.catch")
    text = swap(text, "  const installOwnedUiPatchTurn = async (instanceId: number, turn: WireTurnResult): Promise<readonly WireTurnResult[]> => {\n", "  const installOwnedUiPatchTurn = async (instanceId: number, turn: WireTurnResult, arrived: WireTurnResult[] = []): Promise<readonly WireTurnResult[]> => {\n", "intake.signature")
    text = swap(text, "      supplemental.push(...acknowledgedTurns);\n", "      supplemental.push(...acknowledgedTurns);\n      arrived.push(...acknowledgedTurns);\n", "intake.collect")
    return swap(text, 'import { collectUiAcknowledgementTurnsV1 } from "./acknowledgement-order.ts";\n', 'import { collectUiAcknowledgementTurnsV1 } from "./acknowledgement-order.ts";\nimport { typedOperationRouterForActor } from "../📬️typed-result/🟦️.ts";\n', "intake.import")


def main():
    for tree in [Path(a) for a in sys.argv[1:]] or TREES:
        if str(tree).startswith(str(HOME / ".l/3f08/c")):
            sys.exit("sealed captures are read only")
        outputs = {path: edit((tree / path).read_text()) for path, edit in ((TYPED, lambda text: arrivals_typed(typed(text))), (SETTLE, settle), (DRIVE, lambda text: arrivals_natural(arrivals_drive(drive(text)))), (LOADER, loader), (INTAKE, arrivals_intake))}
        outputs[f"{FOLDER}/🔣️.json"] = json.dumps(CASES, indent=2) + "\n"
        outputs[f"{FOLDER}/🟦️.test.ts"] = LAW_TEXT
        for path, text in outputs.items():
            target = tree / path
            if not (target.exists() and target.read_text() == text):
                print(f"{tree.name}: wrote {path.split('🧱️elements/')[1]}")
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_text(text)
        for path in OLD:
            (tree / path).unlink(missing_ok=True)


main()
