import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { cargoProvenanceRowsDigestV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
import { assertPublishedHeldBuildSourcesV1 } from "../🟦️.ts";
import cases from "./🔣️.json" with { type: "json" };

for (const row of cases) test(row.name, async () => {
  const temp = process.env.SEMIO_TICKET_DIR ? resolve(process.env.SEMIO_TICKET_DIR, "🗑️generated") : tmpdir();
  await mkdir(temp, { recursive: true });
  const base = await mkdtemp(join(temp, "play-held-source-"));
  const live = join(base, "live"), held = join(base, "held"), receipt = join(base, "receipt.json");
  const names = ["SEMIO_SOURCE_SNAPSHOT", "SEMIO_SOURCE_SNAPSHOT_RECEIPT"] as const;
  const previous = names.map(name => process.env[name]);
  try {
    await mkdir(live);
    await mkdir(held);
    const digest = "sha256:" + "a".repeat(64);
    await writeFile(receipt, JSON.stringify({ version: 1, digest, files: 1, copied: 1, removed: 0, rounds: 1, consistent: true, seconds: 0, liveRoot: live, snapshotRoot: held, mode: "root" }));
    process.env[names[0]] = digest;
    if (row.omitReceipt) delete process.env[names[1]];
    else process.env[names[1]] = receipt;
    if (row.live) await writeFile(join(live, "source"), row.live);
    if (row.held !== null) await writeFile(join(held, "source"), row.held);
    if (row.absent) await writeFile(join(held, "absent"), row.absent);
    if (row.wrongOriginal) await mkdir(join(base, "other"));
    const rows = [["source", createHash("sha256").update("correct").digest("hex")], ["absent", null]] as const;
    const cut = { sources: rows, sourceTreeDigest: cargoProvenanceRowsDigestV1(rows) };
    const result = assertPublishedHeldBuildSourcesV1(cut, held, row.wrongOriginal ? join(base, "other") : live);
    if (row.expected) await result;
    else await expect(result).rejects.toThrow(row.reason);
  } finally {
    names.forEach((name, i) => { if (previous[i] === undefined) delete process.env[name]; else process.env[name] = previous[i]; });
    await rm(base, { recursive: true, force: true });
  }
});
