import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";

const directCopies = ["🧾️receipt.json", "🧾️transpile.json", "🔣️.json", "🛂️.descriptor.semio", "🟨️.js", "🌉️bridge.js"];
const digest = bytes => createHash("sha256").update(bytes).digest("hex");

/** 🧬️ Computes the staged factory text after the declared static core name substitutions. */
export function expectedFactory(source, coreFiles) {
  const names = new Map(Object.entries(coreFiles).map(([served, entry]) => [entry.raw, served]));
  if (!names.size) throw new Error("Missing verified editor cores");
  const references = RegExp([...names.keys()].map(RegExp.escape).join("|"), "gu");
  const seen = new Set();
  const expected = source.replace(references, raw => { seen.add(raw); return names.get(raw); });
  if (seen.size !== names.size) throw new Error("Staged editor factory does not reference its declared core set");
  return expected;
}

/** 🔗️ Reconciles critical editor scripts and metadata with the staged module. */
export async function verifyStaticModule(staged, output, coreFiles) {
  const names = Object.values(coreFiles);
  if (!names.length) throw new Error("Missing verified editor cores");
  const factory = names[0].raw.split(".core", 1)[0] + ".js";
  const checks = await Promise.all([...directCopies, factory].map(async name => {
    const [original, served] = await Promise.all([readFile(join(staged, name)), readFile(join(output, name))]);
    const expected = name === factory ? Buffer.from(expectedFactory(original.toString("utf8"), coreFiles)) : original;
    if (!expected.equals(served)) throw new Error("Served editor module differs from its stage: " + name);
    return [name, { sha256: digest(served), bytes: served.byteLength }];
  }));
  return Object.fromEntries(checks);
}
