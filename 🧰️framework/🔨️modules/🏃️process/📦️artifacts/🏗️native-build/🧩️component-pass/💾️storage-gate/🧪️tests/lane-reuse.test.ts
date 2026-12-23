/** 🧩️ Contract: a lane kept for the next component of a closure gives up only what the next writer needs, dependants before their dependencies, and the units an earlier component finished there are not charged again; Python decides the same.
 * @see ../🧬️schema/🔣️.json */
import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { testPythonV1 } from "../../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import { reclaimablePassFilesV1 } from "../../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import { readRetainedAttemptV1, reclaimDemandV1, reclaimWhileV1, retainedBatchBytesV1, retainRunUnitsV1, observeRetainedFileV1, writeRetainedAttemptV1, type RetainedLedgerV1 } from "../🟦️.ts";
import fixture from "./🧫️fixtures/lane-reuse.json" with { type: "json" };

test("a kept lane: partial reclaim, dependants first, and credit across two components, as the independent model says", () => {
  const lane = mkdtempSync(join(tmpdir(), "lane-reuse-"));
  try {
    const removed = fixture.reclaim.map((row) => {
      let headroom = row.headroom;
      const sizes = new Map(row.files as [string, number][]), gone: string[] = [];
      const outcome = reclaimWhileV1([...sizes.keys()], () => reclaimDemandV1({ headroomBytes: headroom, remainingBytes: row.remaining, stageBytes: row.stage, reserveBytes: row.reserve }), (file) => { gone.push(file); headroom += sizes.get(file)!; return sizes.get(file)!; });
      expect(gone, row.name).toEqual(row.removed);
      expect(outcome, row.name).toEqual({ files: gone.length, bytes: gone.reduce((sum, file) => sum + sizes.get(file)!, 0) });
      return gone;
    });
    const order = fixture.order, units = (order.units as [string, number[]][]).map(([name, dependencies]) => ({ pkg_id: name, target: { name, kind: ["lib"], src_path: name }, profile: { codegen_units: null }, platform: order.target, mode: "build", features: [], dependencies: dependencies.map((index) => ({ index })) }));
    const messages = order.announced.map((name) => ({ package_id: name, target: { name, kind: ["lib"] }, features: [], filenames: [`/t/${order.target}/lib${name}.rlib`] }));
    const ordered = reclaimablePassFilesV1(messages, order.target, new Set(order.live), { version: 1, units, roots: [2] } as never).filter((file) => file.endsWith(".rlib")).map((file) => file.slice(file.lastIndexOf("/lib") + 4, -5));
    expect(ordered).toEqual(order.expected);

    const rows = fixture.ledger.first as [string, string, number][], context = { lane, source: fixture.ledger.source, toolchain: fixture.ledger.toolchain };
    const records = rows.map(([key, file, bytes]) => { const directory = join(lane, key.split("@")[0]!); mkdirSync(directory); writeFileSync(join(directory, file), Buffer.alloc(bytes)); return { key, artifact: join(directory, file.replace(/^lib|\.rlib$/gu, "")), exit: 0 }; });
    const first: RetainedLedgerV1 = { attempt: undefined };
    retainRunUnitsV1(first, context, records, new Set());
    writeRetainedAttemptV1(first.attempt!);
    for (const [key, file] of rows) if (fixture.ledger.removed.includes(file)) rmSync(join(lane, key.split("@")[0]!, file));
    const next = readRetainedAttemptV1(lane);
    expect(next).toEqual(first.attempt!);
    const charges = (fixture.ledger.charges as [string, number][]).map(([key, bytes]) => ({ key, bytes })), batch = { bytes: charges.reduce((sum, row) => sum + row.bytes, 0), charges };
    expect(retainedBatchBytesV1(batch, context, next, observeRetainedFileV1).credit).toBe(fixture.ledger.credit);
    expect(retainedBatchBytesV1(batch, { ...context, source: fixture.ledger.otherSource }, next, observeRetainedFileV1).credit).toBe(0);

    const input = fileURLToPath(new URL("./🧫️fixtures/lane-reuse.json", import.meta.url)), oracle = fileURLToPath(new URL("./🐍️oracle/🧩️lane-reuse.py", import.meta.url));
    const model = spawnSync(testPythonV1() ?? "python3", ["-I", oracle, input, join(lane, schema.definitions.Policy.const.retainedFile)], { encoding: "utf8" });
    expect(model.status, model.stderr).toBe(0);
    expect(JSON.parse(model.stdout)).toEqual({ reclaim: removed, order: ordered, credit: fixture.ledger.credit });

    writeFileSync(join(lane, schema.definitions.Policy.const.retainedFile), "{");
    expect(readRetainedAttemptV1(lane)).toBeUndefined();
  } finally { rmSync(lane, { recursive: true, force: true }); }
});
