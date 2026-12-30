import { createHash } from "node:crypto";
import { isAbsolute, resolve } from "node:path";

const [cut, expectedBinarySha] = process.argv.slice(2);
if (!cut || !isAbsolute(cut) || (expectedBinarySha && !/^[0-9a-f]{64}$/u.test(expectedBinarySha))) {
  throw new Error("Provide an absolute retained cut and optionally the expected compiler binary SHA-256");
}
const root = resolve(".cache/b/p/m/browser/release/tools/descriptor-emitter/darwin");
const sha256 = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const binary = Bun.file(resolve(root, "semio-plugin-describe"));
const receipt = Bun.file(resolve(root, "compilation/receipt.json"));
const index = Bun.file(resolve(root, ".semio-artifact.json"));
const [compiledBytes, receiptBytes, manifest] = await Promise.all([binary.bytes(), receipt.bytes(), index.json()]);
const provenance = JSON.parse(new TextDecoder().decode(receiptBytes)) as {
  cwd: string;
  status: number;
  cancelled: boolean;
  strings: string[];
  inputs: [number, string, string][];
};
const claimedRoot = provenance.cwd + "/";
const native = Buffer.from(compiledBytes);
const binarySha = sha256(native);
const rows = new Map<string, string>();
for (const [pathIndex, kind, expected] of provenance.inputs) {
  const claimed = provenance.strings[pathIndex];
  if (kind !== "file" || !claimed?.startsWith(claimedRoot)) continue;
  const relative = claimed.slice(claimedRoot.length);
  const target = resolve(cut, relative);
  if (!target.startsWith(cut + "/")) throw new Error("Receipt path escaped the cut");
  const previous = rows.get(relative);
  if (previous !== undefined && previous !== expected) throw new Error("Receipt disagrees on one source input");
  rows.set(relative, expected);
}
const sources = [...rows];
const discrepancies: Array<{ relative: string; expected: string; observed: string }> = [];
for (let offset = 0; offset < sources.length; offset += 32) {
  const observations = await Promise.all(sources.slice(offset, offset + 32).map(async ([relative, expected]) => {
    const bytes = await Bun.file(resolve(cut, relative)).bytes().catch(() => undefined);
    const observed = bytes ? sha256(bytes) : "missing";
    return observed === expected ? null : { relative, expected, observed };
  }));
  for (const observation of observations) if (observation) discrepancies.push(observation);
}
const indexed = Array.isArray(manifest.files) && manifest.files.includes("semio-plugin-describe") && manifest.files.includes("compilation/receipt.json");
const arm64 = native.length > 8 && native.readUInt32LE(0) === 0xfeedfacf && native.readUInt32LE(4) === 0x0100000c;
console.log({
  cut,
  receiptCut: provenance.cwd,
  publishedAt: new Date(index.lastModified).toISOString(),
  binaryBytes: native.length,
  binarySha,
  receiptSha: sha256(receiptBytes),
  sourcesChecked: sources.length,
  indexed,
  arm64,
  receiptStatus: provenance.status,
  cancelled: provenance.cancelled,
  discrepancies,
});
if (!indexed || !arm64 || !sources.length || discrepancies.length || provenance.status !== 0 || provenance.cancelled ||
    (expectedBinarySha && binarySha !== expectedBinarySha)) process.exitCode = 1;
