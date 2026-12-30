/** 🔬️ Checks the preview leaf against installed Three types and the actual delta contract with bounded dependencies. */
import * as assert from "node:assert/strict";
import { resolve } from "node:path";
import ts from "typescript";

const leaf = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧱️instance-layers/🧬️component-preview/🟦️.ts");
const gesture = await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧮️gumball-math/🟦️.ts").text();
const delta = gesture.match(/^export type WorldGumballLivePreviewDelta =\n[\s\S]+?;\n\n/m)?.[0];
assert.ok(delta);
const adapterModule = resolve(import.meta.dir, "installed-three-adapter.d.ts");
const deltaModule = resolve(import.meta.dir, "source-delta.d.ts");
const modules = new Map([
  [adapterModule, 'export { Box3, BufferAttribute, BufferGeometry, Group, Object3D, Quaternion, Sphere as ThreeSphere, Vector3 } from "three";'],
  [deltaModule, delta],
]);
const options: ts.CompilerOptions = {
  module: ts.ModuleKind.ESNext,
  moduleResolution: ts.ModuleResolutionKind.Bundler,
  target: ts.ScriptTarget.ESNext,
  allowImportingTsExtensions: true,
  strict: true,
  noUncheckedIndexedAccess: true,
  noEmit: true,
  skipLibCheck: true,
  types: [],
};
const host = ts.createCompilerHost(options);
const source = host.getSourceFile.bind(host);
host.getSourceFile = (name, language, onError, create) => {
  const declaration = modules.get(name);
  return declaration ? ts.createSourceFile(name, declaration, language) : source(name, language, onError, create);
};
host.resolveModuleNames = (names, importer) => names.map(name => {
  if (importer === leaf) {
    if (name === "@semio-tech/ui-react") return { resolvedFileName: adapterModule, extension: ts.Extension.Dts };
    if (name.endsWith("/🧮️gumball-math/🟦️.ts")) return { resolvedFileName: deltaModule, extension: ts.Extension.Dts };
  }
  return ts.resolveModuleName(name, importer, options, host).resolvedModule;
});
const program = ts.createProgram([leaf], options, host);
const diagnostics = ts.getPreEmitDiagnostics(program);
assert.equal(diagnostics.length, 0, ts.formatDiagnosticsWithColorAndContext(diagnostics, host));
console.log("Component preview leaf typecheck passed with installed Three declarations and the authored delta wire.");
