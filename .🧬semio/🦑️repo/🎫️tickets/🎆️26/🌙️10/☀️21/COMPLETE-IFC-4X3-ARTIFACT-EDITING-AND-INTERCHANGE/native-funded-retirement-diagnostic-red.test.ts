import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
const ticket = ".\ud83e\uddecsemio/\ud83e\udd91\ufe0frepo/\ud83c\udfab\ufe0ftickets/\ud83c\udf86\ufe0f26/\ud83c\udf19\ufe0f10/\u2600\ufe0f21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE";
import * as fs from "node:fs";
import * as pathApi from "node:path";
const ownerPath = resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🪦️funded-retirement/🟦️.ts");
const loadGate = async (probe = fs.lstatSync) => {
  if (process.env.SEMIO_IFC_DIAG_OVERLAY !== "1") return import(ownerPath);
  let source = readFileSync(ownerPath, "utf8");
  if (createHash("sha256").update(source).digest("hex") !== "db5e9c4f54e467ae9a118de98e28daf4c307ab4ba2eef7f73b4357e67d82ebfe") throw Error("Pinned owner changed");
  const original = "/** 🔎️ Routes only actual funded-retirement sidecars to their authoritative recovery owner. */\nexport function persistentFundedRetirementPendingV1(directory:string):boolean{\n requirePersistentFundedRetirementProjectedPathsV1(directory,[]);\n return [protocol.recordSuffix,protocol.pendingSuffix,protocol.quarantineSuffix].some(suffix=>lstatSync(directory+suffix,{throwIfNoEntry:false})!==undefined);\n}\n\n/** 🔒️ Refuses opening an image with an unfinished funded retirement. */\nexport function requirePersistentFundedRetirementSettledV1(directory:string):void{\n if(persistentFundedRetirementPendingV1(directory))throw Error(\"Unsettled funded retirement retained\");\n}";
  const candidate = "function persistentFundedRetirementFirstV1(directory:string):\"record\"|\"pending\"|\"quarantine\"|undefined{\n requirePersistentFundedRetirementProjectedPathsV1(directory,[]);\n for(const [kind,suffix] of [[\"record\",protocol.recordSuffix],[\"pending\",protocol.pendingSuffix],[\"quarantine\",protocol.quarantineSuffix]] as const)if(lstatSync(directory+suffix,{throwIfNoEntry:false})!==undefined)return kind;\n return undefined;\n}\n\n/** 🔎️ Routes only actual funded-retirement sidecars to their authoritative recovery owner. */\nexport function persistentFundedRetirementPendingV1(directory:string):boolean{\n return persistentFundedRetirementFirstV1(directory)!==undefined;\n}\n\n/** 🔒️ Refuses opening an image with an unfinished funded retirement. */\nexport function requirePersistentFundedRetirementSettledV1(directory:string):void{\n const sidecar=persistentFundedRetirementFirstV1(directory);\n if(sidecar===undefined)return;\n const childIdentity=createHash(\"sha256\").update(\"semio.native-retirement.child.v1\\0\"+directory).digest(\"hex\");\n const cause=Object.freeze({version:1,purpose:\"native-funded-retirement-unsettled\",childIdentity,sidecar});\n const error=new Error(\"Unsettled funded retirement retained\",{cause});\n error.stack=error.name+\": \"+error.message;\n throw error;\n}";
  if (!source.includes(original) || source.split(original).length !== 2) throw Error("Exact gate anchor changed");
  source = source.replace(original, candidate).replace(/^import .*$/gm, "").replace(/^export /gm, "");
  const js = new Bun.Transpiler({ loader: "ts" }).transformSync(source + "\nreturn {requirePersistentFundedRetirementSettledV1};");
  const ownerDir = pathApi.dirname(ownerPath);
  const schema = JSON.parse(readFileSync(join(ownerDir, "🔣️schema.json"), "utf8"));
  const commandSchema = JSON.parse(readFileSync(join(ownerDir, "../🧬️schema/🔣️.json"), "utf8"));
  const ports = { constants:fs.constants, closeSync:fs.closeSync, fstatSync:fs.fstatSync, lstatSync:probe, openSync:fs.openSync, readdirSync:fs.readdirSync, isAbsolute:pathApi.isAbsolute, join, resolve, schema, commandSchema, createHash };
  return new Function(...Object.keys(ports), js)(...Object.values(ports));
};
const gate = await loadGate();
const progress = await import(resolve("\ud83e\uddf0\ufe0fframework/\ud83d\udd28\ufe0fmodules/\ud83c\udfc3\ufe0fprocess/\ud83c\udfd7\ufe0fbuild/\ud83d\udde3\ufe0flanguage/\ud83d\udce3\ufe0fprogress/\ud83d\udfe6\ufe0f.ts"));
const vectors = JSON.parse(readFileSync(join(ticket, "native-funded-retirement-diagnostic-vectors.json"), "utf8"));
const hash = (tag: string, value: string) => createHash("sha256").update(tag + "\0" + value).digest("hex");
const suffix: Record<string, string> = { record: ".funded-retirement.json", pending: ".funded-retirement.pending", quarantine: ".funded-retirement.quarantine" };
const generated = join(ticket, "\ud83d\uddd1\ufe0fgenerated");
mkdirSync(generated, { recursive: true });
test.each(vectors.cases)("$name", (row: any) => {
  const root = mkdtempSync(resolve(generated, "funded-diag-"));
  const child = join(root, "child");
  const db = new Database(":memory:");
  try {
    mkdirSync(child);
    const markers = row.markers.map((name: string) => name.replace("-symlink", ""));
    for (const name of row.markers) {
      const kind = name.replace("-symlink", "");
      const path = child + suffix[kind];
      if (name.endsWith("-symlink")) symlinkSync(join(root, "absent"), path);
      else if (kind === "quarantine") mkdirSync(path);
      else writeFileSync(path, "{}");
    }
    const oracle = db.query("select exists(select value from json_each(?1) intersect select value from json_each(?2)) as refused").get(JSON.stringify(markers), JSON.stringify(Object.keys(suffix))) as { refused: number };
    expect(Boolean(oracle.refused)).toBe(row.outcome === "refuse");
    const first = db.query("select ordered.value as kind from json_each(?1) ordered where exists(select 1 from json_each(?2) actual where actual.value=ordered.value) order by ordered.key limit 1").get(JSON.stringify(Object.keys(suffix)), JSON.stringify(markers)) as { kind: string } | null;
    expect(first?.kind ?? null).toBe(row.diagnostic?.sidecar ?? null);
    if (!oracle.refused) {
      expect(() => gate.requirePersistentFundedRetirementSettledV1(child)).not.toThrow();
      return;
    }
    let failure: any;
    try { gate.requirePersistentFundedRetirementSettledV1(child); } catch (error) { failure = error; }
    expect(failure?.message).toBe("Unsettled funded retirement retained");
    expect(failure?.cause).toEqual({ version: 1, purpose: "native-funded-retirement-unsettled", childIdentity: hash("semio.native-retirement.child.v1", child), sidecar: row.diagnostic.sidecar });
    expect(failure.message).not.toContain(root);
    expect(JSON.stringify(failure.cause)).not.toContain(root);
    expect(progress.faultReferenceV1(failure)).toBe("27bc568c");
    const detail = progress.faultDetailLineV1(failure);
    const chain = JSON.parse(detail.slice(detail.indexOf("[{")));
    expect(JSON.parse(chain[1].message)).toEqual(failure.cause);
    const stored = progress.recordFaultV1(failure, {}, root);
    expect(stored).toBe(join(root, "27bc568c.log"));
    const written = readFileSync(stored, "utf8");
    const storedChain = JSON.parse(written.slice(written.indexOf("[{")));
    expect(JSON.parse(storedChain[1].message)).toEqual(failure.cause);
  } finally {
    db.close();
    rmSync(root, { recursive: true, force: true });
  }
});

test("first sidecar stops later probes", async () => {
  if (process.env.SEMIO_IFC_DIAG_OVERLAY !== "1") return;
  for (const [index, sidecar] of [[0, "record"], [1, "pending"], [2, "quarantine"]] as const) {
    let calls = 0;
    const patched = await loadGate((() => { const at = calls++; if (at < index) return undefined; if (at === index) return {}; throw Error("later sidecar must not be read"); }) as typeof fs.lstatSync);
    let failure: any;
    try { patched.requirePersistentFundedRetirementSettledV1(resolve("fixture", "child")); } catch (error) { failure = error; }
    expect(calls).toBe(index + 1);
    expect(failure?.message).toBe("Unsettled funded retirement retained");
    expect(failure?.cause?.sidecar).toBe(sidecar);
  }
});

test("fault detail output omits host paths", () => {
  const root = mkdtempSync(resolve(generated, "funded-boundary-"));
  try {
    const child = join(root, "child");
    mkdirSync(child);
    writeFileSync(child + suffix.pending, "{}");
    let failure: any;
    try { gate.requirePersistentFundedRetirementSettledV1(child); } catch (error) { failure = error; }
    const lines: string[] = [];
    progress.reportBoundaryErrorV1(failure, { environment: { SEMIO_LANGUAGE: "en", SEMIO_FAULT_DETAIL: "1" }, faultDirectory: root, write: (line: string) => lines.push(line), setExitCode: () => {} });
    expect(lines.join("\n").includes(process.cwd())).toBe(false);
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test("sanitized error candidate reaches local and public boundary without a path", () => {
  const root = mkdtempSync(resolve(generated, "funded-safe-boundary-"));
  try {
    const cause = { version: 1, purpose: "native-funded-retirement-unsettled", childIdentity: "a".repeat(64), sidecar: "pending" };
    const failure = new Error("Unsettled funded retirement retained", { cause });
    failure.stack = failure.name + ": " + failure.message;
    const lines: string[] = [];
    progress.reportBoundaryErrorV1(failure, { environment: { SEMIO_LANGUAGE: "en", SEMIO_FAULT_DETAIL: "1" }, faultDirectory: root, write: (line: string) => lines.push(line), setExitCode: () => {} });
    expect(lines.join("\n").includes(process.cwd())).toBe(false);
    expect(lines.join("\n")).toContain("27bc568c");
    const stored = readFileSync(join(root, "27bc568c.log"), "utf8");
    const chain = JSON.parse(stored.slice(stored.indexOf("[{")));
    expect(JSON.parse(chain[1].message)).toEqual(cause);
  } finally { rmSync(root, { recursive: true, force: true }); }
});
