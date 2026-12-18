import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdir, mkdtemp, readdir, rm, writeFile} from "node:fs/promises";
import {join, resolve} from "node:path";

const source = "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
const {captureCheckoutSnapshotV1, checkoutSnapshotBaseV1} = await import(resolve(source));

test("the snapshot owner admits writes before staging and counts pending file copies", async () => {
  const generated = join(import.meta.dirname, "🗑️generated");
  await mkdir(generated, {recursive: true});
  const scratch = await mkdtemp(join(generated, "cut-"));
  const workspace = join(scratch, "w");
  const files = {"first": "1234567", "second": "123456789"};
  const environment = {SEMIO_LAND_CACHE: scratch, SEMIO_LANGUAGE: "en"};
  const base = checkoutSnapshotBaseV1(workspace, environment);
  const request = {workspace, state: join(scratch, "m"), entries: Object.keys(files), environment, settle: false as const, observation: {settleMilliseconds: 0}, retention: {minimumFreeBytes: 0}};
  using db = new Database(":memory:");
  const limit = db.query<{bytes: number}, [string]>("select sum(length(value)) as bytes from json_each(?)").get(JSON.stringify(files))!.bytes;
  const refusal = Error("fixture disk admission");
  let baseCreated = false;
  try {
    await mkdir(workspace);
    await Promise.all(Object.entries(files).map(([name, text]) => writeFile(join(workspace, name), text)));
    await expect(captureCheckoutSnapshotV1({...request, guardWrite: () => { throw refusal; }})).rejects.toBe(refusal);
    await expect(readdir(base)).rejects.toMatchObject({code: "ENOENT"});
    baseCreated = true;
    const observed: number[] = [];
    await expect(captureCheckoutSnapshotV1({...request, guardWrite: (copied: number, pending: number) => {
      observed.push(copied + pending);
      if (copied + pending >= limit) throw refusal;
    }})).rejects.toBe(refusal);
    expect(observed[0]).toBe(0);
    expect(observed).toContain(limit);
    expect((await readdir(base)).filter(name => name.startsWith(".t") || /^[a-f0-9]{12}$/u.test(name))).toEqual([]);
    const admitted = await captureCheckoutSnapshotV1({...request, guardWrite: (copied: number, pending: number) => {
      expect(copied + pending).toBeLessThanOrEqual(limit);
    }});
    expect(admitted.bytes).toBe(limit);
  } finally {
    if (baseCreated) await rm(base, {recursive: true, force: true});
    await rm(scratch, {recursive: true, force: true});
  }
});
