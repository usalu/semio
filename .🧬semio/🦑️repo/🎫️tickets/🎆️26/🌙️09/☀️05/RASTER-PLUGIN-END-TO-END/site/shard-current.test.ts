import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "bun:test";
import { assertShardCurrentV1 } from "./shard-current.ts";
import { shardWorkerSource } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts";

test("only the worker its source produces passes", async () => {
  const tree = resolve(import.meta.dir, "../../../../../../../.."), folder = mkdtempSync(join(tmpdir(), "shard-")), file = join(folder, "worker.js");
  try {
    await assert.rejects(assertShardCurrentV1(tree, file), /missing/u);
    writeFileSync(file, shardWorkerSource());
    await assertShardCurrentV1(tree, file);
    assert.equal(createHash("sha256").update(readFileSync(file)).digest("hex"), new Bun.CryptoHasher("sha256").update(shardWorkerSource()).digest("hex"));
    writeFileSync(file, shardWorkerSource().replace("adoption", "adopted"));
    await assert.rejects(assertShardCurrentV1(tree, file), /stale/u);
  } finally { rmSync(folder, { recursive: true, force: true }); }
});
