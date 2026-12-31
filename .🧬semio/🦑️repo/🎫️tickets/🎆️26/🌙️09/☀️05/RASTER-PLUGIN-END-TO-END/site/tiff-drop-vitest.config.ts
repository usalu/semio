import {fileURLToPath} from "node:url";
import {defineConfig} from "vitest/config";
export default defineConfig({root:fileURLToPath(new URL("../../../../../../../../",import.meta.url)),test:{include:["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🛬️picked-files/tiff-alias.test.ts","🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🛬️picked-files/🟦️.ts","🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🚪️host-io/🧪️tests/svg-picture.test.ts"],environment:"node",maxWorkers:1}});
