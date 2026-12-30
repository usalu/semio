import { afterEach, expect, test } from "bun:test";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import Ajv from "ajv";
import { recordHousePairV1 } from "./bim-house-pair-evidence.mjs";
import schema from "./house-paired-receipt.schema.json" with { type: "json" };
import vector from "./house-paired-receipt.vectors.json" with { type: "json" };

const scratch = join(import.meta.dir, "🗑️generated");
const roots: string[] = [];
const valid = new Ajv().compile(schema);

afterEach(async () => {
  await Promise.all(roots.splice(0).map(path => rm(path, { recursive: true, force: true })));
});

async function files() {
  await mkdir(scratch, { recursive: true });
  const dir = await mkdtemp(join(scratch, "house-pair-"));
  roots.push(dir);
  const target = { bcf: join(dir, "Family-House.bcfzip"), ifc: join(dir, "Family-House.ifc"),
    log: join(dir, "house-bcf-ifc.log"), output: join(dir, "house-paired-receipt.json") };
  await Promise.all([writeFile(target.bcf, vector.bcf), writeFile(target.ifc, vector.ifc)]);
  return target;
}

const metadata = { sourceCut: "a".repeat(64), sourceRoot: import.meta.dir, componentSha256: "b".repeat(64),
  provenanceSha256: "c".repeat(64), publicationSha256: "d".repeat(64) };

const report = { pairedHouseIssues: [{ guid: "controlled" }],
  artifactSha256: { bcf: vector.bcfSha256, ifc: vector.ifcSha256 } };
const outputLine = (row = report) => "repo notice\n" + JSON.stringify(row) + "\nFinished\n";

test("records exact before, parsed, and after artifact hashes with the verified publication", async () => {
  const target = await files();
  const order: string[] = [];
  await recordHousePairV1(target, metadata, async () => {
    order.push("parse");
    await writeFile(target.log, outputLine());
  }, async () => { order.push("recheck"); });
  const observed = JSON.parse(await readFile(target.output, "utf8"));
  expect(valid(observed)).toBe(true);
  expect(observed.artifacts).toEqual({ bcf: { file: "Family-House.bcfzip", sha256: vector.bcfSha256 },
    ifc: { file: "Family-House.ifc", sha256: vector.ifcSha256 } });
  expect(order).toEqual(["parse", "recheck"]);
});

for (const mode of ["missing", "duplicate", "mismatch", "changed", "publication", "oracle"] as const) {
  test("does not issue evidence for " + mode, async () => {
    const target = await files();
    await expect(recordHousePairV1(target, metadata, async () => {
      if (mode === "oracle") throw Error("required oracle failed");
      if (mode === "changed") await writeFile(target.ifc, "changed");
      const content = mode === "missing" ? "no oracle report\n" : mode === "duplicate" ? outputLine() + outputLine()
        : mode === "mismatch" ? outputLine({ ...report, artifactSha256: { ...report.artifactSha256, ifc: "0".repeat(64) } }) : outputLine();
      await writeFile(target.log, content);
    }, async () => { if (mode === "publication") throw Error("publication changed"); })).rejects.toThrow();
    expect(await Bun.file(target.output).exists()).toBe(false);
  });
}

test("refuses replacement of existing evidence", async () => {
  const target = await files();
  await writeFile(target.output, "original");
  await expect(recordHousePairV1(target, metadata, () => writeFile(target.log, outputLine()), async () => {})).rejects.toThrow();
  expect(await readFile(target.output, "utf8")).toBe("original");
});
