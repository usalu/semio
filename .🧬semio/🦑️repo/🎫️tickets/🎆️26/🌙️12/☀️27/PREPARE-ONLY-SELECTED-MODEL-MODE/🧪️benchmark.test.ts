import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { expect, it } from "vitest";
import { prepareModel } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/🧊️spatial/🏭️prepare/🟦️.ts";

it("measures the graphic mode against all modes at the selected scale", async () => {
  const { asset } = JSON.parse(readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/walking-commuter/🔣️.json", "utf8"));
  const request = { scale: 100, view: "light-solid", style: "realistic", language: "en", query: { kind: "clip", clip: asset.presentation.defaultClip, timeS: 0 } } as const;
  const measure = async (modes?: readonly ("body" | "thermal" | "structure")[]) => {
    const start = performance.now();
    const model = await prepareModel({ ...asset }, { ...request, ...(modes === undefined ? {} : { modes }) });
    return { ms: Math.round(performance.now() - start), scenes: model.scenes!.length, meshes: model.meshes.length };
  };
  const selected = await measure(["body"]);
  const all = await measure();
  const generated = join(import.meta.dirname, "🗑️generated");
  mkdirSync(generated, { recursive: true });
  writeFileSync(join(generated, "benchmark.json"), JSON.stringify({ asset: asset.id, selected, all }));
  expect(selected.scenes).toBe(1);
  expect(all.scenes).toBe(3);
});
