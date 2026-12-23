import {defineConfig} from "vitest/config";
import {fileURLToPath} from "node:url";
export default defineConfig({
  resolve:{alias:{"bun:test":fileURLToPath(import.meta.resolve("vitest"))}},
  test:{include:["🧰️framework/🔨️modules/🗺️surface/🎨️paint/🧪️tests/🫥️missing-images/🟦️.ts","🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⚙️EngineCanvas/🧪️tests/🖌️wgpu-paint2d-engine/🚚️image-content-laws/🟦️.ts"],fileParallelism:false},
});
