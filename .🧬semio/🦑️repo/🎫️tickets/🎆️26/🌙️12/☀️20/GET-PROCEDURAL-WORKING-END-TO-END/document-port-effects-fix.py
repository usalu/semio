#!/usr/bin/env python3
"""📤️ A document-port turn also carries the program's host effects (a preview tick waiting for the next turn): they are published
like any background turn instead of being dropped by the port's receipt and merge filters. `document-port-effects-fix.py <tree>...`
(no argument: release27, import27, live)."""
import json, sys
from pathlib import Path

HOME = Path.home()
TREES = [HOME / ".l/3f08/release27", HOME / ".l/3f08/import27", HOME / "Documents/semio"]
P = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime"
LOADER = f"{P}/🧩️module-loader/🟦️.ts"
SPLIT = f"{P}/🧩️module-loader/document-port-effects.ts"
FOLDER = f"{P}/🧩️module-loader/🧪️tests/📤️document-port-effects"

MODULE = '''import { shellFrameBytes, type WireVariant } from "../🪝️wire-codec/🟦️.ts";

/** 📤️ Splits one document-port turn: what the port itself consumes (shell frames and backbone messages) and the host effects the
 * turn carried besides, which the port must hand on; an answer to the port's own request is neither. */
export function splitDocumentPortEffectsV1(effects: readonly WireVariant[], instanceId: number): { readonly port: WireVariant[]; readonly host: WireVariant[] } {
  const port: WireVariant[] = [], host: WireVariant[] = [];
  for (const effect of effects) {
    if (effect.tag === "respond") continue;
    const message = effect.tag === "send-message" ? effect.val as { readonly target?: WireVariant } | undefined : undefined;
    (shellFrameBytes(effect, instanceId) || message?.target?.tag === "backbone" ? port : host).push(effect);
  }
  return { port, host };
}
'''

CASES = {
    "instance": 1,
    "effects": [
        {"id": "backbone-message", "to": "port", "effect": {"tag": "send-message", "val": {"target": {"tag": "backbone", "val": "doc://a"}, "payload": [1]}}},
        {"id": "preview-tick", "to": "host", "effect": {"tag": "dispatch-action", "val": {"action": "flowEvalTick"}}},
        {"id": "extension-call", "to": "host", "effect": {"tag": "invoke-extension", "val": {"extensionId": "draw", "req": 7}}},
        {"id": "job-start", "to": "host", "effect": {"tag": "spawn-job", "val": {"kind": "compact"}}},
        {"id": "answer", "to": "nobody", "effect": {"tag": "respond", "val": {"req": 3}}},
    ],
}

LAW = '''/** 📤️ LAW: no host effect of a document-port turn is lost: each is consumed by the port or handed on, in order. Corpus `🔣️.json`. */
import { expect, test } from "bun:test";
import { splitDocumentPortEffectsV1 } from "../../document-port-effects.ts";
import law from "./🔣️.json";

test("a document-port turn hands on every host effect it does not consume", () => {
  const split = splitDocumentPortEffectsV1(law.effects.map((row) => row.effect) as never, law.instance);
  for (const to of ["port", "host"] as const) expect(split[to]).toEqual(law.effects.filter((row) => row.to === to).map((row) => row.effect) as never);
  expect(split.port.length + split.host.length).toBe(law.effects.filter((row) => row.to !== "nobody").length);
});
'''


def swap(text, old, new, label):
    if text.count(old) != 1:
        sys.exit(f"anchor {label}: found {text.count(old)} times")
    return text.replace(old, new, 1)


def loader(text):
    if "splitDocumentPortEffectsV1" in text:
        return text
    head = '    const settle = (events: readonly ShardEventEnvelope[]) => withTypedOperationCall(actorId, `document-port#${instanceId}`, (call) => serializeCommandIngressForActor(actorId, async () => {\n'
    text = swap(text, head, head.replace("const settle =", "const turn ="), "loader.turn")
    start = text.index(head.replace("const settle =", "const turn ="))
    end = text.index("    }), false);\n", start) + len("    }), false);\n")
    text = text[:end] + '''    const settle = async (events: readonly ShardEventEnvelope[]) => {
      const result = await turn(events);
      const { port, host } = splitDocumentPortEffectsV1(result.effects, instanceId);
      if (host.length > 0) {
        try {
          jobs.publishBackgroundTurn(instanceId, host, binding.port, "job-completion", false, activation);
          void jobs.flushReservedJobDrives();
        } catch (failure) { console.warn(`[os-shell] ${host.length} host effect(s) of document-port#${instanceId} discarded`, failure); }
      }
      return { ...result, effects: port };
    };
''' + text[end:]
    return swap(text, '} from "../🪝️wire-codec/🟦️.ts";\n', '} from "../🪝️wire-codec/🟦️.ts";\nimport { splitDocumentPortEffectsV1 } from "./document-port-effects.ts";\n', "loader.import")


def main():
    for tree in [Path(a) for a in sys.argv[1:]] or TREES:
        if str(tree).startswith(str(HOME / ".l/3f08/c")):
            sys.exit("sealed captures are read only")
        outputs = {LOADER: loader((tree / LOADER).read_text()), SPLIT: MODULE, f"{FOLDER}/🔣️.json": json.dumps(CASES, indent=2) + "\n", f"{FOLDER}/🟦️.test.ts": LAW}
        for path, text in outputs.items():
            target = tree / path
            if not (target.exists() and target.read_text() == text):
                print(f"{tree.name}: wrote {path.split('🔌️PluginRuntime/')[1]}")
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_text(text)


main()
