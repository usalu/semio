/** 🔗️ Links the CAD browser entry in memory and lists unresolved files and missing exports. */
import { existsSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";
const R = process.cwd(), esbuild = createRequire(R + "/node_modules/vite/package.json")("esbuild");
const entry = R + "/✏️s/🧑‍💻dev/🎭️variants/📐️cad/🚀️entry/🟦️.ts";
const external = { name: "external", setup(b) {
  b.onResolve({ filter: /^[^./]/ }, a => a.kind === "entry-point" || a.path.startsWith("@semio-tech/") && !/-rs(\/|$)|puzzle-wasm|flow-core|semio-session$/.test(a.path) ? undefined : { path: a.path, external: true });
  b.onResolve({ filter: /\?|\.(css|svg|png|jpg|wasm|glb|ttf|woff2?)$/ }, a => {
    const path = a.path.split("?", 1)[0];
    if (path.startsWith(".") && path.endsWith(".css") && !existsSync(resolve(a.resolveDir, path))) {
      return { errors: [{ text: "Missing local stylesheet " + path }] };
    }
    return { path: a.path, external: true };
  });
} };
try { const r = await esbuild.build({ entryPoints: [entry], bundle: true, write: false, format: "esm", platform: "browser", outdir: "/nowhere", jsx: "automatic", logLevel: "silent", plugins: [external], metafile: true }); console.log("ok", Object.keys(r.metafile.inputs).length); }
catch (e) { process.exitCode = 1; console.log(e.errors.length, "errors"); for (const x of e.errors.slice(0, 80)) console.log((x.location?.file ?? "") + ":" + (x.location?.line ?? "") + " " + x.text.slice(0, 200)); }
