const { existsSync, writeFileSync } = require("node:fs");
const path = require("node:path");

const [configFile, output] = process.argv.slice(2).map(file => path.resolve(file));
const paths = {
  "dom-accessibility-api": ["node_modules/dom-accessibility-api/dist/index.d.ts"],
  "@semio-tech/framework-surface-rs": [".cache/b/p/m/browser/release/wasm-packages/c31d3002bfa916304f57c297/framework_surface.d.ts"],
  "@semio-tech/framework-editor-rs": [".cache/b/p/m/browser/release/wasm-packages/901f7777ac37d0b41cc143fe/framework_editor.d.ts"],
  "@semio-tech/flow-core": [".cache/b/p/m/browser/release/flow/flow_core.d.ts"],
  "@semio-tech/flow-core/🌐️flow-browser.js": [".cache/b/p/m/browser/release/flow/🌐️browser/🟦️.d.ts"],
};
for (const locations of Object.values(paths)) {
  const declaration = path.resolve(locations[0]);
  if (!existsSync(declaration)) throw new Error(`Published declaration is missing: ${declaration}`);
  locations[0] = declaration;
}
writeFileSync(output, JSON.stringify({
  extends: configFile,
  compilerOptions: { paths, incremental: false, noEmit: true },
}, null, 2));
