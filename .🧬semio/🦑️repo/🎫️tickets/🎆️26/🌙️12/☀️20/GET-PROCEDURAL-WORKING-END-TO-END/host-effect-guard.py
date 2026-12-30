#!/usr/bin/env python3
"""🧯️ The structural guard on top of host-effect-custody.py and document-port-effects-fix.py: custody ends when the call ends, success or
failure; a host effect then neither published nor consumed by a named consumer is published by the actor's sink and logged with the
call's kind. Publication of a call's result therefore runs inside the call. `host-effect-guard.py <tree>...` (no argument: release27,
import27, live)."""
import json, re, sys
from pathlib import Path

HOME = Path.home()
TREES = [HOME / ".l/3f08/release27", HOME / ".l/3f08/import27", HOME / "Documents/semio"]
P = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime"
TYPED, DRIVE, LOADER = (f"{P}/{name}/🟦️.ts" for name in ("📬️typed-result", "🚚️handle-turn-drive", "🧩️module-loader"))
FOLDER = f"{P}/📬️typed-result/🧪️tests/🧳️host-effect-custody"


def swap(text, old, new, label):
    if text.count(old) != 1:
        sys.exit(f"anchor {label}: found {text.count(old)} times")
    return text.replace(old, new, 1)


def typed(text):
    if "markHostEffectsConsumedV1" in text:
        return text
    text, count = re.subn(r"const publishedHostEffects = new WeakSet<WireVariant>\(\);[\s\S]*?\n(?=export async function withTypedOperationCall)", '''const takenHostEffects = new WeakMap<WireVariant, string>();

/** 🧳️ Names who took host effects out of a call's custody; the guard at the end of the call leaves them alone. */
export function markHostEffectsConsumedV1(effects: readonly WireVariant[], consumer: string): void {
  for (const effect of effects) takenHostEffects.set(effect, consumer);
}

/** 🧳️ Marks host effects as handed to their one router. */
export function markHostEffectsPublishedV1(effects: readonly WireVariant[]): void {
  markHostEffectsConsumedV1(effects, "router");
}

''', text)
    if count != 1:
        sys.exit(f"anchor typed.marks: found {count} times")
    text = swap(text, "publishedHostEffects.has(effect)", "takenHostEffects.has(effect) && effect.tag !== \"respond\"" if False else "takenHostEffects.has(effect)", "typed.filter")
    text = swap(text, "const kept = effects.filter((effect) => !takenHostEffects.has(effect) && !typedOperationResult(effect));", "const kept = effects.filter((effect) => effect.tag !== \"respond\" && !takenHostEffects.has(effect) && !typedOperationResult(effect));", "typed.respond")
    text = swap(text, "      this.releaseSink(kept);\n", "      this.releaseSink(kept);\n      console.warn(`[os-shell] ${kept.length} host effect(s) left over by ${owner} were published: ${kept.map((effect) => effect.tag).join(\", \")}`);\n", "typed.log")
    head = text.index("export async function withTypedOperationCall<T>(")
    end = text.index("\n}\n", head) + 3
    body = text[head:end]
    body = swap(body, "body: (call: TypedOperationCall) => Promise<T>, adopts = true): Promise<T> {", "body: (call: TypedOperationCall) => Promise<T>, adopts = true, publish?: (value: T) => void | Promise<void>): Promise<T> {", "typed.signature")
    body = swap(body, "    return value;\n  } catch (error) {\n    router.release(call);\n    throw error;\n  } finally {\n", "    await publish?.(value);\n    return value;\n  } finally {\n    router.release(call);\n", "typed.finally")
    return text[:head] + body + text[end:]


def drive(text):
    if "markHostEffectsConsumedV1" in text or "async (settled) => {" in text:
        return text
    text = swap(text, "true, activation, call));\n        publishBackgroundTurn(instanceId, settled.effects, port ?? undefined, \"timer\", false, activation);\n",
                "true, activation, call), true, (turn) => publishBackgroundTurn(instanceId, turn.effects, port ?? undefined, \"timer\", false, activation));\n", "drive.timer")
    text = swap(text, """true, activation, call);
    });
    publishBackgroundTurn(instanceId, settled.effects, port, "job-completion", invocation, activation, reserved ? job : undefined);
""", """true, activation, call);
    }, true, (turn) => publishBackgroundTurn(instanceId, turn.effects, port, "job-completion", invocation, activation, reserved ? job : undefined));
""", "drive.job")
    head = re.search(r"            \}, ([^\n]*?)\), false,\n          \);\n", text)
    if not head:
        sys.exit("anchor drive.drain: not found")
    push = "          if (frames.length > 0) turnOutcomes.push({ instanceId, frames });\n"
    stop = text.index(push, head.end()) + len(push)
    publication = text[head.end():stop]
    text = text[:head.start()] + f"            }}, {head[1]}), false, async (settled) => {{\n" + "".join("  " + line if line.strip() else line for line in publication.splitlines(True)) + "            },\n          );\n" + text[stop:]
    opening = "      const result = await withTypedOperationCall(actorId, `command#${instanceId}`, (call) => runCommandIngress("
    closing = "cancelsRunningOperation(inspected.actionId) ? false : inspected.adoptsTypedOperation);\n"
    after = "      requireActorId(instanceId);\n      activation.assertActive();\n      const outFrames: Uint8Array[] = [];\n"
    last = "      scope.unsolicitedHostEffects.publish(instanceId, partition.unsolicited.map(wireEffectToFriendly).filter((effect) => effect !== null));\n"
    a = text.index(opening)
    b = text.index(closing, a) + len(closing)
    c = text.index(after, b)
    d = text.index(last, c) + len(last)
    if c != b:
        sys.exit("anchor drive.command: publication does not follow the call")
    inner = text[c:d].replace("      const outFrames: Uint8Array[] = [];\n", "")
    call = text[a:b]
    call = call[:-len(");\n")] + ", (result) => {\n" + "".join("  " + line if line.strip() else line for line in inner.splitlines(True)) + "      });\n"
    return text[:a] + "      const outFrames: Uint8Array[] = [];\n" + call + text[d:]


def loader(text):
    if "markHostEffectsConsumedV1" in text:
        return text
    port = re.search(r"ownedUiRefreshResponse\(instanceId, actorId, request, routeHostEffects\(instanceId, effects, ([^\n]*?), \"other\", activation\), turnFault\)", text)
    if not port:
        sys.exit("anchor loader.refresh-response: not found")
    text = text[:port.start()] + "ownedUiRefreshResponse(instanceId, actorId, request, effects, turnFault)" + text[port.end():]
    text = swap(text, "        }, false);\n      } catch (error) {\n        const explained", f"""        }}, false, (value) => {{
          requireActorId(instanceId);
          activation.assertActive();
          value.effects = routeHostEffects(instanceId, value.effects, {port[1]}, "other", activation);
        }});
      }} catch (error) {{
        const explained""", "loader.refresh-publish")
    a = text.index("    const settle = async (events: readonly ShardEventEnvelope[]) => {\n      const result = await turn(events);\n")
    b = text.index("    };\n", text.index("      return { ...result, effects: port };\n", a)) + len("    };\n")
    head = text.index("    const turn = (events: readonly ShardEventEnvelope[]) => withTypedOperationCall(")
    tail = text.index("    }), false);\n", head)
    call = text[head:tail]
    call = swap(call, "const turn = (events: readonly ShardEventEnvelope[]) =>", "const turn = (events: readonly ShardEventEnvelope[], publish: (result: WireTurnResult) => void) =>", "loader.port-turn")
    text = text[:head] + call + "    }), false, publish);\n" + text[tail + len("    }), false);\n"):a] + '''    const settle = async (events: readonly ShardEventEnvelope[]) => {
      let consumed: WireVariant[] = [];
      const result = await turn(events, (settled) => {
        const { port, host } = splitDocumentPortEffectsV1(settled.effects, instanceId);
        consumed = port;
        markHostEffectsConsumedV1(port, "document-port");
        if (host.length === 0) return;
        jobs.publishBackgroundTurn(instanceId, host, binding.port, "job-completion", false, activation);
        void jobs.flushReservedJobDrives();
      });
      return { ...result, effects: consumed };
    };
''' + text[b:]
    if "type WireTurnResult" not in text:
        text = swap(text, "wirePatchSurfaceId, type WireVariant } from \"../🪝️wire-codec/🟦️.ts\";", "wirePatchSurfaceId, type WireTurnResult, type WireVariant } from \"../🪝️wire-codec/🟦️.ts\";", "loader.turn-type")
    text, count = re.subn(r'import \{ (?=[^\n]*withTypedOperationCall \} from "\.\./📬️typed-result/🟦️\.ts";)', "import { markHostEffectsConsumedV1, ", text)
    if count != 1:
        sys.exit(f"anchor loader.import: found {count} times")
    return text


CASES = {
    "receiver": 7,
    "operation": "21",
    "faultLane": 11,
    "turns": 3,
    "carriers": ["first", "middle", "last", "every"],
    "kinds": ["open", "command", "timer", "job-completion", "host-receipt", "operation-drain", "natural-source", "original-media", "refresh-ui", "extension-completion", "document-port", "document-query"],
    "consumptions": ["publishes-all", "publishes-none", "publishes-the-first", "consumes-the-first"],
    "outcomes": [
        {"id": "refusal", "fault": {"code": "toolRun.busy", "message": "a run is already live"}},
        {"id": "stale", "fault": {"code": "interactive-job.stale", "message": "the document moved on"}},
        {"id": "parked-refusal", "fault": {"code": "toolRun.busy", "message": "a run is already live"}},
        {"id": "abort"},
        {"id": "timeout"},
        {"id": "caller-disposed"},
        {"id": "publication-fails"},
        {"id": "success"},
    ],
}

LAW_TEXT = '''/** 🧳️ LAW: whatever kind of call it is and whatever ends it, each host effect its turns carried is taken exactly once: by the call's
 * own publication or named consumer, else by the actor's sink, which logs it. Every kind of call in the runtime's source is in the
 * corpus `🔣️.json`, so a new call path cannot lose an effect unnoticed. */
import { describe, expect, test } from "bun:test";
import { Buffer } from "node:buffer";
import { readFileSync } from "node:fs";
import law from "./🔣️.json";
import { consumeTypedOperationEffects, markHostEffectsConsumedV1, markHostEffectsPublishedV1, typedOperationRouterForActor, withTypedOperationCall, type TypedOperationCall } from "../../🟦️.ts";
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
  return { tag: "send-message", val: { target: { tag: "shell", val: String(law.receiver) }, payload: Array.from(Buffer.concat([Buffer.from("semio.typed-operation-page.v1\\\\0"), body, payload])) } };
}

const dispatch = (action: string): Effect => ({ tag: "dispatch-action", val: { action } });
const actions = (effects: readonly Effect[]) => effects.map((effect) => (effect.val as { readonly action: string }).action);
const carried = (carrier: string) => Array.from({ length: law.turns }, (_, turn) => (carrier === "every" || ["first", "middle", "last"][turn] === carrier ? [dispatch(`tick-${turn}`)] : []));

async function quietly<T>(run: () => Promise<T>): Promise<{ readonly value: T; readonly logged: string[] }> {
  const logged: string[] = [], original = console.warn;
  console.warn = (message: unknown) => void logged.push(String(message));
  try { return { value: await run(), logged }; } finally { console.warn = original; }
}

describe("no kind of call loses a host effect", () => {
  for (const kind of law.kinds)
    for (const outcome of law.outcomes)
      for (const consumption of law.consumptions)
        test(`${kind}, ${outcome.id}, ${consumption}`, async () => {
          let failures = 0;
          for (const carrier of law.carriers) {
            const actorId = `${kind}:${outcome.id}:${consumption}:${carrier}`;
            const router = typedOperationRouterForActor(actorId);
            const routed: string[] = [], published: string[] = [];
            router.releaseSink = (effects) => void routed.push(...actions(effects as never));
            const turns = carried(carrier), all = turns.flat();
            const take = () => {
              const taken = consumption === "publishes-all" ? all : consumption === "publishes-none" ? [] : all.slice(0, 1);
              if (consumption === "consumes-the-first") markHostEffectsConsumedV1(taken as never, "the law");
              else markHostEffectsPublishedV1(taken as never);
              published.push(...actions(taken));
            };
            const { logged } = await quietly(() => withTypedOperationCall(actorId, `${kind}#1`, async (call: TypedOperationCall) => {
              for (const effects of turns) await call.accept(effects as never);
              if (outcome.id === "abort") throw new DOMException("aborted", "AbortError");
              if (outcome.id === "timeout") throw new Error("plugin.command-ingress-stalled");
              if (outcome.id === "caller-disposed") router.close(call);
              if (outcome.id === "refusal" || outcome.id === "stale") consumeTypedOperationEffects([faultPage(outcome.fault!)] as never, call);
              if (outcome.id === "parked-refusal") call.takeFault = () => JSON.stringify(outcome.fault);
              return all;
            }, true, () => {
              if (outcome.id === "publication-fails") throw new Error("publication");
              take();
            }).then(() => true, () => false));
            expect([...published, ...routed].sort()).toEqual(actions(all).sort());
            expect(routed).toEqual(actions(all).filter((action) => !published.includes(action)));
            expect(logged.length).toBe(routed.length > 0 ? 1 : 0);
            if (routed.length > 0) expect(logged[0]).toContain(`left over by ${actorId}:${kind}#1`);
          }
          expect(failures).toBe(0);
        });

  test("every kind of call in the runtime is in the corpus", () => {
    const sources = ["../../🟦️.ts", "../../../🚚️handle-turn-drive/🟦️.ts", "../../../🧩️module-loader/🟦️.ts"].map((path) => readFileSync(new URL(path, import.meta.url), "utf8")).join("\\n");
    const kinds = [...new Set([...sources.matchAll(/withTypedOperationCall\\([\\w.]+,\\s*`([a-z-]+)#/g)].map((match) => match[1]!))];
    expect(kinds.sort()).toEqual([...law.kinds].sort());
  });

  test("a rejection read in a continuation turn that carries nothing keeps the earlier turns' effects", async () => {
    const actorId = "continuation";
    const routed: string[] = [];
    typedOperationRouterForActor(actorId).releaseSink = (effects) => void routed.push(...actions(effects as never));
    const idle = { uiPatches: [], effects: [], status: { tag: "idle" }, nextWake: null };
    let crossings = 0;
    const activation = { actorId, assertActive() {}, turn: async () => (crossings++ === 0 ? { ...idle, effects: [faultPage(law.outcomes[1]!.fault!)] } : idle) };
    await quietly(() => withTypedOperationCall(actorId, "command#1", async (call) => settleAcknowledgedPluginTurns(actorId, [{ ...idle, effects: [dispatch("tick")] }] as never, [{ kind: "message", payload: { source: { tag: "shell", val: 1 }, payload: [] } }] as never, undefined, activation as never, call)).catch(() => {}));
    expect(routed).toEqual(["tick"]);
  });

  test("an answer to the port's own request is nobody's host effect", async () => {
    const routed: unknown[] = [];
    typedOperationRouterForActor("respond").releaseSink = (effects) => void routed.push(...effects);
    await withTypedOperationCall("respond", "document-query#1", async (call) => void (await call.accept([{ tag: "respond", val: {} }] as never)));
    expect(routed).toEqual([]);
  });

  test("effects nobody can take are discarded with a log line", async () => {
    typedOperationRouterForActor("retired").releaseSink = () => { throw new Error("actor retired"); };
    const { logged } = await quietly(() => withTypedOperationCall("retired", "command#1", async (call) => { await call.accept([dispatch("tick")] as never); throw new Error("retired"); }).catch(() => {}));
    expect(logged[0]).toContain("1 host effect(s) of retired:command#1 discarded: dispatch-action");
  });
});
'''


def main():
    for tree in [Path(a) for a in sys.argv[1:]] or TREES:
        if str(tree).startswith(str(HOME / ".l/3f08/c")):
            sys.exit("sealed captures are read only")
        outputs = {path: edit((tree / path).read_text()) for path, edit in ((TYPED, typed), (DRIVE, drive), (LOADER, loader))}
        outputs[f"{FOLDER}/🔣️.json"] = json.dumps(CASES, indent=2) + "\n"
        outputs[f"{FOLDER}/🟦️.test.ts"] = LAW_TEXT.replace("          let failures = 0;\n", "").replace("          expect(failures).toBe(0);\n", "")
        for path, text in outputs.items():
            target = tree / path
            if not (target.exists() and target.read_text() == text):
                print(f"{tree.name}: wrote {path.split('🔌️PluginRuntime/')[1]}")
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_text(text)


main()
