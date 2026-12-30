import actual from "./draw-mounted-raster-lane-input-vitest-dec30.mjs";

const dependency = "}, [scene?.layersJson, scene?.rasterSourcesJson, scene?.framing]);";
const hook = "/📐️Canvas2dHost/🔶️scene/🟦️.tsx";
export default {
  ...actual,
  plugins: [{
    name: "ignore-raster-only-canvas-sync-for-negative-test",
    enforce: "pre",
    transform(code, id) {
      if (!id.endsWith(hook)) return;
      if (code.split(dependency).length !== 2) throw Error("Canvas scene sync effect moved");
      return code.replace(dependency, "}, [scene?.layersJson, scene?.framing]);");
    },
  }],
};
