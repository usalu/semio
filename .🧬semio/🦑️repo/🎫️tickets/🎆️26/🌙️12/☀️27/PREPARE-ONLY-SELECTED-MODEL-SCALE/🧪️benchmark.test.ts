import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { expect, it } from "vitest";
import { prepareModel } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/🧊️spatial/🏭️prepare/🟦️.ts";

it("measures selected and all authored scales on the walking commuter", async () => {
  const { asset } = JSON.parse(readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/walking-commuter/🔣️.json", "utf8"));
  const base = { scale: 100, view: "light-solid", style: "realistic", language: "en", query: { kind: "clip", clip: asset.presentation.defaultClip, timeS: 0 } } as const;
  const measure = async (scales?: readonly number[]) => {
    const start = performance.now();
    const model = await prepareModel({ ...asset }, { ...base, ...(scales === undefined ? {} : { scales }) });
    return { ms: Math.round(performance.now() - start), scenes: model.scenes!.length, meshes: model.meshes.length };
  };
  const selected = await measure();
  const all = await measure([50, 100, 200, 500]);
  const generated = join(import.meta.dirname, "🗑️generated");
  mkdirSync(generated, { recursive: true });
  writeFileSync(join(generated, "benchmark.json"), JSON.stringify({ asset: asset.id, selected, all }));
  expect(selected.scenes).toBe(3);
  expect(all.scenes).toBe(12);
});
