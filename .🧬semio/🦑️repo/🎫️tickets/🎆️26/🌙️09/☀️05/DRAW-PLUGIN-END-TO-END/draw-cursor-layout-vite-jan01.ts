import { resolve } from "node:path";
import { defineConfig } from "vite";
import { semioProductionTestBoundaryVitePlugin } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🚧️production-test-boundary/🟦️.ts";
export default defineConfig({
  plugins:[semioProductionTestBoundaryVitePlugin()],
  build:{lib:{entry:resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🖱️cursors/🟦️.ts"),formats:["es"],fileName:()=>"cursor-idle.js"}}
});
