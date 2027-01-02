import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const generated = join(import.meta.dirname, "🗑️generated");
const output = join(generated, "worker-mount-settlement");
const path = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📤️turn-effects/operation-completions.ts";
const hash = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const baseBytes = readFileSync(join(generated, "bim-candidate-source.json"));
assert.equal(hash(baseBytes), "406d0412c0e039e97c0d03c8908417eb05f3116a5df7d838de9ddc4fc66acb5d");
const base = JSON.parse(baseBytes.toString("utf8"));
const bytes = readFileSync(join(base.root, path));
const before = hash(bytes);
assert.equal(before, "cb1172b9e881cffb5129a7e4996cb45881e5d8cd62f901cbd3bc3a4ce5f58eb1");

function replaceExact(value: string, from: string, to: string) {
    const at = value.indexOf(from);
    assert.ok(at >= 0 && value.indexOf(from, at + from.length) < 0, "Missing or ambiguous source preimage");
    return value.slice(0, at) + to + value.slice(at + from.length);
}

let source = bytes.toString("utf8");
source = replaceExact(source, "reads?: AbortController };", "reads?: AbortController; settle?: (error?: unknown) => void };");
source = replaceExact(source,
    "  /** 🔑 Lends read authority only while the matching issued operation has no terminal result. */",
    `  /** 🧷 Waits for the exact operation's guest acknowledgement and posted action reply. */
  async waitForSettlement(child: object, owner: BrowserActorActionOwnerV1, started: BrowserActorOperationStartV1, signal: AbortSignal): Promise<void> {
    signal.throwIfAborted();
    const birth = this.births.get(key(started.operationId, started.generation));
    if (!birth || birth.child !== child || !browserActorActionOwnerMatchesV1(birth.owner, owner)) throw Error("Operation settlement unavailable");
    if (birth.emitted) return;
    if (birth.settle) throw Error("Operation settlement already waiting");
    return new Promise<void>((resolve, reject) => {
      const finish = (error?: unknown) => {
        signal.removeEventListener("abort", cancel);
        delete birth.settle;
        if (error === undefined) resolve();
        else reject(error);
      };
      const cancel = () => finish(signal.reason ?? Error("Operation settlement cancelled"));
      birth.settle = finish;
      signal.addEventListener("abort", cancel, { once: true });
    });
  }

  /** 🔑 Lends read authority only while the matching issued operation has no terminal result. */`);
source = replaceExact(source,
    "        this.births.delete(id);\n        birth.reads?.abort();",
    "        this.births.delete(id);\n        birth.reads?.abort();\n        birth.settle?.(Error(\"Operation settlement retired\"));");
source = replaceExact(source,
    "    birth.hold?.finish(true);\n    if (!birth.notify) return;",
    "    birth.hold?.finish(true);\n    birth.settle?.();\n    if (!birth.notify) return;");
source = replaceExact(source,
    "      if (!birth.emitted) birth.hold?.finish(false);",
    "      if (!birth.emitted) {\n        birth.settle?.(Error(\"Operation settlement retired\"));\n        birth.hold?.finish(false);\n      }");
const result = Buffer.from(source);
const after = hash(result);
mkdirSync(output);
writeFileSync(join(output, "operation-completions.ts"), result, { flag: "wx" });
writeFileSync(join(output, after), result, { flag: "wx" });
const receipt = Buffer.from(JSON.stringify({
    schema: "semio.bim.source-layer-review/v1",
    changes: [{ path, before, after, stage: "host", source: "object" }],
}, null, 2) + "\n");
writeFileSync(join(output, "review.json"), receipt, { flag: "wx" });
console.log(JSON.stringify({ review: hash(receipt), before, after }));
