import { strict as assert } from "node:assert";
import { readFile, realpath } from "node:fs/promises";
import { basename, isAbsolute, join, resolve } from "node:path";
import { isDeepStrictEqual, parseArgs } from "node:util";
import { snapshotReceiptOfV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts";
import { snapshotOriginOfRootV1, snapshotReceiptFileOfLaneV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧷️origin/🟨️.mjs";
import { snapshotLeaseTakeV1, snapshotRequireLeaseV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🔒️lease/🟦️.ts";
import { snapshotHoldCutV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧊️frozen/🟦️.ts";
import { parseComponentSourcesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import { parseComponentReceiptV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";

const ids = ["process", "process-extension-concrete", "process-extension-metal", "process-extension-robotic", "process-extension-wood"] as const;
const usage = "Pass --base ABSOLUTE --lane NAME --digest sha256:HEX --run-receipt FILE and five model directories in Process, concrete, metal, robotic, wood order";
const { values, positionals } = parseArgs({ allowPositionals: true, options: { base: { type: "string" }, lane: { type: "string" }, digest: { type: "string" }, "run-receipt": { type: "string" } } });
assert.ok(values.base && isAbsolute(values.base) && values.lane && values.lane !== "." && values.lane !== ".." && basename(values.lane) === values.lane && !/[\\/:]/u.test(values.lane) && values.digest && /^sha256:[a-f0-9]{64}$/u.test(values.digest) && values["run-receipt"] && positionals.length === ids.length, usage);
const base = resolve(values.base), lane = values.lane, digest = values.digest, receiptFile = snapshotReceiptFileOfLaneV1(base, lane), root = join(base, lane);
const controller = new AbortController();
const cancel = () => controller.abort(Error("Source comparison cancelled"));
process.once("SIGINT", cancel); process.once("SIGTERM", cancel);
const signal = controller.signal;
const read = (file: string) => readFile(file, { encoding: "utf8", signal });
assert.notEqual(await realpath(values["run-receipt"]), await realpath(receiptFile), "Supply the independently retained original run receipt, not the current lane receipt");
const originalText = await read(values["run-receipt"]);
const original = snapshotReceiptOfV1({ SEMIO_SOURCE_SNAPSHOT_RECEIPT: resolve(values["run-receipt"]) });
assert.ok(original && original.consistent && original.mode === "root" && original.digest === digest && resolve(original.snapshotRoot) === root, "Original run receipt is invalid or does not bind this lane and full digest");
const directories = await Promise.all(positionals.map(directory => realpath(directory)));
assert.equal(new Set(directories).size, ids.length, "Five distinct model directories required");
const evidence = await Promise.all(directories.map(async (directory, index) => {
  const receiptPath = join(directory, "🧾️receipt.json"), sourcePath = join(directory, "🧾️sources.json");
  const [receiptText, sourceText] = await Promise.all([read(receiptPath), read(sourcePath)]);
  const receipt = parseComponentReceiptV1(receiptText), sources = parseComponentSourcesV1(sourceText);
  assert.ok(receipt.profile === "release" && receipt.pluginId === ids[index] && receipt.packageId === "semio:"+ids[index] && receipt.sourceTreeDigest === sources.sourceTreeDigest, "Model source receipt identity or digest differs: "+ids[index]);
  return { receiptPath, sourcePath, receiptText, sourceText, sources };
}));
const release = await snapshotLeaseTakeV1(base, lane, ".lock", process.pid, false);
assert.ok(release, "Outer snapshot lane is busy or unavailable");
let cut: ReturnType<typeof snapshotHoldCutV1> | undefined;
try {
  const recheck = async () => {
    signal.throwIfAborted(); snapshotRequireLeaseV1(release, base, lane, ".lock");
    const current = snapshotReceiptOfV1({ SEMIO_SOURCE_SNAPSHOT_RECEIPT: receiptFile });
    const origin = snapshotOriginOfRootV1(root);
    assert.ok(current && isDeepStrictEqual(current, original) && origin && origin.digest === digest && resolve(origin.snapshotRoot) === root && resolve(origin.liveRoot) === resolve(original.liveRoot), "Lane receipt or origin no longer matches original run receipt");
    assert.equal(await read(values["run-receipt"]!), originalText, "Original receipt changed");
    for (const item of evidence) assert.ok(await read(item.receiptPath) === item.receiptText && await read(item.sourcePath) === item.sourceText, "Model evidence changed during comparison");
    snapshotRequireLeaseV1(release, base, lane, ".lock");
  };
  await recheck();
  cut = snapshotHoldCutV1(join(base, lane+".manifest.json"));
  for (let index = 0; index < evidence.length; index++) {
    const rows = evidence[index]!.sources.rows;
    for (let at = 0; at < rows.length;) {
      signal.throwIfAborted();
      const batch: typeof rows[number][] = [];
      while (at < rows.length && batch.length < 32) {
        const candidate = rows[at]!, key = candidate[0].normalize("NFC").toLowerCase();
        if (batch.some(row => { const other = row[0].normalize("NFC").toLowerCase(); return key === other || key.startsWith(other+"/") || other.startsWith(key+"/"); })) break;
        batch.push(candidate); at++;
      }
      await recheck();
      const selected = await cut.physicalExtent({ base, lane, release }, { version: 1, entries: batch.map(([path]) => ({ path, kind: "file", required: false })) }, digest, signal);
      assert.ok(selected && selected.entries.length === batch.length, "Unresolved physical extent for "+ids[index]+" at "+batch[0]![0]);
      for (let n = 0; n < batch.length; n++) {
        const [path, expected] = batch[n]!, row = selected.entries[n]!;
        assert.ok(row.path === path && (expected === null ? !row.present && row.files.length === 0 : row.present && row.files.length === 1 && row.files[0]!.path === path && row.files[0]!.sha256 === expected), "Source differs: "+ids[index]+" "+path);
      }
      await recheck();
      console.log(ids[index]+": "+at+"/"+rows.length+" source rows compared");
    }
  }
  await recheck();
  console.log("All supplied model source rows matched the held outer snapshot. Model custody and Stage consumption remain unproven.");
} finally {
  cut?.close(); release();
  process.removeListener("SIGINT", cancel); process.removeListener("SIGTERM", cancel);
}
