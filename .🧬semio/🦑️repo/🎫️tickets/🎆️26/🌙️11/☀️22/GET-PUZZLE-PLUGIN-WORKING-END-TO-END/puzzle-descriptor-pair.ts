import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import Ajv from "ajv";
import contract from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🛂️descriptor-verification/🧬️schema/🔣️.json" with { type: "json" };
import { verifySemanticDescriptorPairBytesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";
import { settleComponentDescriptorV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🧩️component-stage/🟦️.ts";

const root = process.cwd();
const ownerRoot = join(root, "🌎️hub", "🧩️compositions", "🧩️puzzle", "🧩️component");
const directory = resolve(import.meta.dir, "🗑️generated", "guest-browser-current");
const packName = "🛂️.descriptor.semio";
const jsonName = "🔣️.json";
const readPair = (source: string) => ({
  packBytes: readFileSync(join(source, packName)),
  jsonBytes: readFileSync(join(source, jsonName)),
});
const verify = ({ packBytes, jsonBytes }: ReturnType<typeof readPair>) => verifySemanticDescriptorPairBytesV1(jsonBytes, packBytes);
const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const observed = readPair(directory);
const committed = readPair(ownerRoot);
const next = verify(observed);
const previous = verify(committed);
const validate = new Ajv({ strict: false, allErrors: true }).compile(contract);
const observedValue = JSON.parse(observed.jsonBytes.toString("utf8"));
if (!validate(observedValue) || !validate(JSON.parse(committed.jsonBytes.toString("utf8"))))
  throw new Error(`The Puzzle descriptor does not satisfy the Ajv schema: ${JSON.stringify(validate.errors)}`);
const appIds = observedValue.manifest.apps.map(({ id }: { id: string }) => id).sort();
const expectedIds = [2, 3, 5].flatMap(dimension =>
  ["editor", "viewer"].map(role => `s.puzzle.puzzle${dimension}d@1/*#${role}`));
if (JSON.stringify(appIds) !== JSON.stringify(expectedIds))
  throw new Error("The actor does not advertise the six Puzzle apps");
const expectedPack = "b270f29d2851a4a2abdc1ea88b721f76638906563621b4699fb3279d551c2ce5";
const previousPack = "8da827e6aab68ccfc5f7153b19d2a3b97f6ed953b4a99afdf053d45e84d81436";
if (next.pluginId !== "puzzle" || next.packageId !== previous.packageId || next.role !== previous.role ||
    next.version !== previous.version || next.semanticSha256 !== expectedPack)
  throw new Error("The isolated actor pair does not match the recorded Puzzle component identity and hash");

const [mode, baseJsonDigest] = process.argv.slice(2);
if (mode === "write") {
  if (previous.semanticSha256 !== previousPack || digest(committed.jsonBytes) !== baseJsonDigest)
    throw new Error("The checked-in Puzzle descriptor pair changed since it was reviewed");
  const target = { pluginId: "puzzle", ownerRoot } as Parameters<typeof settleComponentDescriptorV1>[1];
  settleComponentDescriptorV1(root, target, { directory, profile: "prototype" }, observed, "write");
  const published = readPair(ownerRoot);
  if (!published.packBytes.equals(observed.packBytes) || !published.jsonBytes.equals(observed.jsonBytes))
    throw new Error("The published Puzzle pair differs from the observed actor bytes");
  verify(published);
} else if (mode !== "check") {
  throw new Error("Use check or write with the reviewed JSON SHA-256");
}

console.log(JSON.stringify({ mode, plugin: next.pluginId, package: next.packageId, role: next.role,
  version: next.version, previousPack: previous.semanticSha256, previousJson: digest(committed.jsonBytes),
  observedPack: next.semanticSha256, observedJson: digest(observed.jsonBytes) }));
