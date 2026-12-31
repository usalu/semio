/** 🧩️ Exercises the browser catalog adapter against actual staged Raster session files. */
import assert from "node:assert/strict";
import { resolve } from "node:path";

const root = resolve(process.argv[2]!);
const adapter = resolve("✏️s/🧑‍💻dev/🎭️variants/🖨️raster/🧩️session-catalog/🌐️local.ts");
const files: Record<string, string> = {
  "virtual:semio-playground-session": "🎮️playground-session/🟦️.ts",
  "virtual:semio-playground-plugins": "🔌️plugins.json",
  "virtual:semio-playground-variants": "🎠️playgrounds.json",
};
const built = await Bun.build({
  entrypoints: [adapter],
  target: "bun",
  write: false,
  define: { "import.meta.env.VITE_SEMIO_PLUGIN": JSON.stringify("raster") },
  plugins: [{
    name: "staged-session",
    setup(builder) {
      builder.onResolve({ filter: /^virtual:semio-playground-/u }, args => {
        assert.ok(Object.hasOwn(files, args.path), args.path);
        return { path: resolve(root, files[args.path]!) };
      });
    },
  }],
});
assert.ok(built.success);
assert.equal(built.outputs.length, 1);
const url = "data:text/javascript;base64," + Buffer.from(await built.outputs[0]!.arrayBuffer()).toString("base64");
const { composeSpecificOsCatalogV1 } = await import(url);
const { rows } = composeSpecificOsCatalogV1("https://image.semio-tech.com/", {
  maxBytes: 2_097_152,
  maxRows: 512,
  maxEdges: 4096,
  maxWork: 65_536,
  deadlineMs: 30_000,
  now: () => 0,
  cancelled: () => false,
  progress: () => {},
});
assert.equal(rows.targets.length, 1);
assert.deepEqual(rows.playgrounds.map((row: { app: string }) => row.app), ["s.raster.raster@1/*#editor"]);
const module = new URL(rows.targets[0].moduleUrl);
assert.equal(module.origin, "https://image.semio-tech.com");
assert.equal(decodeURIComponent(module.pathname), "/🔌️plugin-modules/🖨️raster/🌉️bridge.js");
console.log(JSON.stringify({ plugins: rows.targets.length, app: rows.playgrounds[0].app }));
