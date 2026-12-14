import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import fixture from "./cargo-product-collector-custody-dec13.json" with { type: "json" };

const cache = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache");
const { collectIdleLanesV1 } = await import(join(cache, "🧹️gc/🧵️lanes/🟦️.ts"));
const { claimHolderV1 } = await import(join(cache, "🔒️lock/🟦️.ts"));
const { UNIT_CACHE_POLICY_V1 } = await import(join(cache, "🔏️key/🟦️.ts"));

test("an unscoped collector keeps a product lane claimed by a Products-scoped process", async () => {
  const temp = mkdtempSync(join(import.meta.dir, "🗑️generated", "lane-custody-"));
  const root = join(temp, "u"), marks = join(temp, "marks");
  mkdirSync(marks);
  const scope = join(temp, "products"), guard = AbortSignal.timeout(12000);
  const holder = Bun.spawn([process.execPath, join(cache, "🧵️lane/🏊️pool/🎯️product/🧪️tests/⏳️hold-and-wait/📥️holder.ts"), root, fixture.productKey, marks], {
    env: { ...process.env, SEMIO_MACHINE_STATE_SCOPE: "products", SEMIO_MACHINE_STATE_DIRECTORY: scope },
    stdin: "ignore", stdout: "inherit", stderr: "inherit", signal: guard,
  });
  const ready = join(marks, "holder-ready"), release = join(marks, "holder-release");
  const { lanes, locks } = UNIT_CACHE_POLICY_V1.layout, lane = fixture.released.removed[0]!;
  const lanePath = join(root, lanes, lane);
  try {
    while (!existsSync(ready)) {
      guard.throwIfAborted();
      if (holder.exitCode !== null) throw Error("Lane holder exited before readiness");
      await Bun.sleep(20);
    }
    expect(claimHolderV1(join(root, locks), "lane-" + lane)?.pid).toBe(holder.pid);
    const observe = async (dryRun: boolean) => {
      const row = await collectIdleLanesV1(root, { dryRun, needBytes: () => 1, signal: guard });
      return { held: row.held, removed: row.removed.map((outcome: { id: string }) => outcome.id), present: existsSync(lanePath) };
    };
    expect(await observe(true)).toEqual(fixture.held);
    const live = await observe(false);
    expect(live).toEqual(fixture.held);
    writeFileSync(release, "1");
    expect(await holder.exited).toBe(0);
    const idle = await observe(false);
    expect(idle).toEqual(fixture.released);
    using db = new Database(":memory:");
    const verdict = db.query<{ safe: number }, [number, number, number, number]>("SELECT (?1 > 0 AND ?2 = 0 AND ?3 = 0 AND ?4 = 1) AS safe");
    expect(verdict.get(live.held, live.removed.length, idle.held, idle.removed.length)?.safe).toBe(1);
  } finally {
    writeFileSync(release, "1");
    await holder.exited;
    rmSync(temp, { recursive: true, force: true });
  }
}, 16000);
