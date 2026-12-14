/** 🗜️ The one ZIP of the complete file set of an asset, checked against the files without parsing any of them: the manifest lists exactly the planned names, every file still on disk has the bytes and the sha-256 of the manifest (a file consumed by the ZIP has none to check), the ZIP has no duplicate member and exactly the members of the set, and every member has the length and the sha-256 the manifest records for its file. A split sweep checks the groups with the format oracles (which parse the FBX, GLB and JSON files) and this unit once for the whole set.
 *
 * @see ../🧮️units/🟦️.ts — the unit `<asset>#zip` that runs it
 * @see ../🔍️oracles/🟦️.ts — `auditFiles`, which checks the same members per group
 */
import { createHash } from "node:crypto";
import { unzipSync } from "fflate";
import type { Asset } from "../../../🧬️schema/🟦️.ts";
import { type Finding, type SetFile, zipNames } from "../🔍️oracles/🟦️.ts";

const MAX_PATH = 256;
const sha = (bytes: Uint8Array): string => createHash("sha256").update(bytes).digest("hex");

/** 🧪️ The findings of the set of `asset` in `files` (the manifest rows), read through `read`, against the planned names. */
export function auditZipSet(asset: Asset, files: readonly SetFile[], read: (file: string) => Uint8Array | undefined, planned: readonly { readonly kind: string; readonly name: string }[]): Finding[] {
  const findings: Finding[] = [];
  const byName = new Map(files.filter((f) => f.asset === asset.id).map((f) => [f.file.slice(asset.id.length + 1), f]));
  const expected = planned.map((p) => p.name);
  const missing = expected.filter((n) => !byName.has(n));
  const extra = [...byName.keys()].filter((n) => !expected.includes(n));
  if (missing.length > 0) findings.push({ check: "set", item: asset.id, message: `manifest lacks ${missing.join(", ")}` });
  if (extra.length > 0) findings.push({ check: "set", item: asset.id, message: `manifest lists unplanned ${extra.join(", ")}` });
  const members = new Map<string, { readonly length: number; readonly sha256: string }>();
  let zipFile: SetFile | undefined;
  let data: Uint8Array | undefined;
  for (const p of planned) {
    const entry = byName.get(p.name);
    if (entry === undefined) continue;
    const bytes = read(entry.file);
    if (bytes !== undefined && bytes.length !== entry.bytes) findings.push({ check: "set", item: entry.file, message: `${entry.file} has ${bytes.length} bytes, manifest ${entry.bytes}` });
    if (bytes !== undefined && sha(bytes) !== entry.sha256) findings.push({ check: "set", item: entry.file, message: `${entry.file} does not hash to the manifest` });
    if (entry.file.length + 1 > MAX_PATH) findings.push({ check: "set", item: entry.file, message: `relative path of ${entry.file.length} characters` });
    if (p.kind === "zip") {
      zipFile = entry;
      data = bytes;
    } else members.set(`${p.kind}/${p.name}`, { length: entry.bytes, sha256: entry.sha256 });
  }
  if (zipFile === undefined || data === undefined) return [...findings, { check: "set", item: "zip", message: "the set has no ZIP" }];
  const names = zipNames(data);
  if (new Set(names).size !== names.length) findings.push({ check: "set", item: "zip", message: `duplicate members: ${names.filter((n, i) => names.indexOf(n) !== i).join(", ")}` });
  const wanted = [...members.keys()];
  if ([...names].sort().join("|") !== [...wanted].sort().join("|")) findings.push({ check: "set", item: "zip", message: `members differ: ${names.length} found, ${wanted.length} expected` });
  for (const name of wanted) {
    const inFile = members.get(name)!;
    const inZip = unzipSync(data, { filter: (member) => member.name === name })[name];
    if (inZip === undefined || inFile.length !== inZip.length || sha(inZip) !== inFile.sha256) findings.push({ check: "set", item: name, message: "zip member differs from its file" });
  }
  return findings;
}
