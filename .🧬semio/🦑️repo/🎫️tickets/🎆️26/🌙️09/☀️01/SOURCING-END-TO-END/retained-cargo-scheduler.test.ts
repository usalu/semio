import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, relative, sep } from "node:path";
import { captureCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { ADMISSION_PROTOCOL_DIGEST_V1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔏️protocol/🟦️.ts";
import { schedulerCargoSelectionV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts";
import { requireNativeBuildSchedulerCompatibilityV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts";
import { retainedCargoSchedulerRootV1, withRetainedCargoSchedulerV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🧰️native-helpers/📸️retained/🟦️.ts";
import rows from "./retained-cargo-scheduler-vectors.json" with { type: "json" };

test("independent scheduler manifest is selected from its exact cut and scope requires an issued invocation", async () => {
  const area = mkdtempSync(join(import.meta.dir, "🗑️generated/t")), workspace = join(area, "w");
  const previous = process.env.SEMIO_LAND_CACHE;
  process.env.SEMIO_LAND_CACHE = join(area, "c");
  try {
    const path = relative(process.cwd(), schedulerCargoSelectionV1(false, "release").manifest);
    const manifest = join(workspace, path);
    mkdirSync(dirname(manifest), { recursive: true });
    const data = (protocol: string) => '[package.metadata.semio.admission]\nprotocol = "' + protocol + '"\n';
    const options = { workspace, state: join(area, "s"), entries: [path.split(sep)[0]!], settle: false as const };
    writeFileSync(manifest, data("0".repeat(64)));
    const product = await captureCheckoutSnapshotV1(options);
    writeFileSync(manifest, data(ADMISSION_PROTOCOL_DIGEST_V1));
    const scheduler = await captureCheckoutSnapshotV1(options);
    const cuts = { product, scheduler };
    using db = new Database(":memory:");
    const decide = db.query("SELECT CASE WHEN ?1=0 THEN 'refused' WHEN ?2=1 THEN 'scheduler' ELSE 'absent' END AS result");
    for (const row of rows) {
      const selection = cuts[row.selection as keyof typeof cuts];
      const requested = cuts[row.requested as keyof typeof cuts];
      const read = () => requireNativeBuildSchedulerCompatibilityV1({
        cwd: selection.root, originCwd: workspace, schedulerFromPreparedCut: true, environment: { SEMIO_BUILD_MODE: "release" },
      });
      const oracle = decide.get(Number(selection.digest === scheduler.digest), Number(requested.root === product.root)) as { result: string };
      expect(oracle.result, row.name).toBe(row.expected);
      if (row.expected === "refused") expect(read, row.name).toThrow();
      else if (row.expected === "scheduler") expect(read().manifest, row.name).toBe(join(scheduler.root, path));
      else expect(retainedCargoSchedulerRootV1(workspace, {} as never, {} as never, requested.root), row.name).toBeUndefined();
    }
    await expect(withRetainedCargoSchedulerV1(workspace, {} as never, {} as never, product.root, scheduler.digest, async () => {
      throw Error("unissued body must remain inaccessible");
    })).rejects.toThrow();
  } finally {
    if (previous === undefined) delete process.env.SEMIO_LAND_CACHE;
    else process.env.SEMIO_LAND_CACHE = previous;
    rmSync(area, { recursive: true, force: true });
  }
});
