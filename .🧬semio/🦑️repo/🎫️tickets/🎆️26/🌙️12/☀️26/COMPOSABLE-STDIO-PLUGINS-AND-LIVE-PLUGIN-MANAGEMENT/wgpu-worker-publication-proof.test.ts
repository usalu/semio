import { expect, mock, test } from "bun:test";
import { mkdir, mkdtemp, readFile, rm, stat, writeFile } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";
import { Database } from "bun:sqlite";
import cases from "./wgpu-worker-carrier.cases.json";
const projection = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📽️projection/🟦️.ts", import.meta.url);
const builder = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🏗️builder/🟦️.ts", import.meta.url);
const root = resolve(import.meta.dirname, "../../../../../../..");
let rendered: { path: string; content: string }[] = [];
mock.module(projection.href, () => ({ renderWgpuPackageArtifacts: async () => ({ nodes: rendered }) }));
const { generateFrameWorker } = await import(builder.href) as typeof import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🏗️builder/🟦️.ts");

test("the frame and plugin-store worker publication refuses unverified candidates without writing either file", async () => {
  const scratch = await mkdtemp(join(import.meta.dirname, "🗑️generated", "wp-"));
  const db = new Database(":memory:");
  const oracle = db.query<{ valid: number }, [string]>(`select
    (instr(?1,'credentials: "omit",') > 0 OR instr(?1,'credentials: "omit" }') > 0 OR instr(?1,'credentials: ''omit'' }') > 0)
    AND instr(?1,'?token=') = 0 AS valid`);
  try {
    const bundle = join(scratch, "packages", "ts");
    const frame = join(scratch, "🎞️frame-worker", "🤖️generated", "🟨️.js");
    const store = join(scratch, "👷️plugin-store-worker", "🤖️generated", "🟨️.js");
    const contents = () => Promise.all([readFile(frame, "utf8"), readFile(store, "utf8")]);
    for (const path of [frame, store]) await mkdir(dirname(path), { recursive: true });

    for (const row of [...cases].sort((a, b) => Number(a.valid) - Number(b.valid))) {
      const expected = Boolean(oracle.get(row.source)?.valid);
      expect(expected).toBe(row.valid);
      await Promise.all([writeFile(frame, "prior frame"), writeFile(store, "prior store")]);
      const source = 'const marker = "semioWgpuWorkerBootstrap duplicate-boot InteractiveWorkerScheduler";' + row.source;
      rendered = [{ path: relative(root, frame), content: source }, { path: relative(root, store), content: "replacement store" }];
      if (expected) {
        await generateFrameWorker(bundle);
        expect(await contents()).toEqual([source, "replacement store"]);
        const before = await Promise.all([stat(frame, { bigint: true }), stat(store, { bigint: true })]);
        await generateFrameWorker(bundle);
        const after = await Promise.all([stat(frame, { bigint: true }), stat(store, { bigint: true })]);
        expect(after.map(item => [item.ino, item.mtimeNs])).toEqual(before.map(item => [item.ino, item.mtimeNs]));
      } else {
        await expect(generateFrameWorker(bundle)).rejects.toThrow("legacy credential carriers");
        expect(await contents()).toEqual(["prior frame", "prior store"]);
      }
    }
  } finally {
    db.close();
    await rm(scratch, { recursive: true, force: true });
  }
});
