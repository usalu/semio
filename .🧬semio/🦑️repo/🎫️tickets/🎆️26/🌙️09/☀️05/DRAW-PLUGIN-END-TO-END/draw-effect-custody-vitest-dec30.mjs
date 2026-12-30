import base from "./draw-preview-demand-vitest-dec30.mjs";
const unavailable = new Map([
  ["./✂️section/🪈️cylinder/🟦️.ts", ["🖋️drawing/🟦️.ts", "analyticSectionBodies"]],
]);
export default {
  ...base, resolve: { alias: [...base.resolve.alias, { find: /^bun:test$/, replacement: "vitest" }] }, plugins: [...base.plugins, { name: "unavailable-drawing-3d-test", enforce: "pre",
  resolveId(id, importer) { const item = unavailable.get(id); if (item && importer?.endsWith(item[0])) return "\0draw-filter-test:" + item[1]; },
  load(id) { if (id.startsWith("\0draw-filter-test:")) return 'export function '+id.split(":")[1]+'(){ throw Error("unrelated 3D geometry in Canvas2d test"); }'; }
  }],
  test: { environment: "node", include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🎞️camera-paint-count/effect-custody.test.ts"] }
};
