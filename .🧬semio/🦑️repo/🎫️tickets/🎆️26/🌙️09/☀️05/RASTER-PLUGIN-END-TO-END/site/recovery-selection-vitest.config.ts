import {fileURLToPath} from "node:url";
import {defineConfig} from "vitest/config";
export default defineConfig({root:fileURLToPath(new URL("../../../../../../../../",import.meta.url)),esbuild:{jsx:"automatic"},test:{include:["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧩️component/recovery-selection.test.tsx"],environment:"jsdom",maxWorkers:1}});
