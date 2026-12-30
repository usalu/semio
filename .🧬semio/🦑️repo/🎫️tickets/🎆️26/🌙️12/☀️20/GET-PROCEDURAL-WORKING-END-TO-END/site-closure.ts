/** 🧾️ Proves the relative import closure of the site build: the tooling that runs live, and the host the bundle reads from the capture through its package aliases. Usage: SEMIO_OWNED_SOURCE_SNAPSHOT=<capture> repo <this file> */
import { existsSync } from "node:fs";
import { join } from "node:path";
const root = process.cwd(), capture = process.env.SEMIO_OWNED_SOURCE_SNAPSHOT!;
const { importClosure } = await import(join(root, "🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/📥️input/🟦️.ts"));
const play = "🏢️semio-tech/🎡️play", F = "🧰️framework";
const report = (name: string, closure: any) => {
  console.log(name, closure.files.length, "files,", closure.missing.filter((r: any) => !r.lazy).length, "static missing,", closure.missing.filter((r: any) => r.lazy).length, "lazy missing");
  for (const row of closure.missing) console.log(`  ${row.lazy ? "lazy" : "STATIC"} ${row.from} -> ${row.path}`);
};
report("tooling (live)", importClosure(["📜️script.ts", `${play}/📜️script.ts`, `${play}/🔨️modules/🌀️procedural-site/📜️script.ts`, `${play}/🏗️builder/🌐️vite/🟦️.ts`], () => root));
const aliases = [
  `${F}/🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx`, `${F}/🔨️modules/🖱️ui/🎯️targets/⚛️react/🎠️runtime/🟦️.ts`, `${F}/📦️packages/🟦️typescript/🟦️.ts`,
  `${F}/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx`, `${F}/🛍️products/💻️os/📦️packages/🟦️typescript/🟦️.ts`,
  `${F}/🔨️modules/🖼️canvas/🎨️react-renderer/📦️packages/🟦️typescript/🟦️.tsx`, `${F}/🔨️modules/♾️infinite/🌍️world/🎨️r3f/📦️packages/🟦️typescript/🟦️.tsx`, `${F}/🔨️modules/🖼️assets/📦️packages/🟦️typescript/🟦️.ts`, "✏️s/🧑‍💻dev/🧩️catalog/🟦️.ts",
];
report("host (capture)", importClosure(aliases.filter((path) => existsSync(join(capture, path))), () => capture));
console.log("alias entries absent from the capture:", aliases.filter((path) => !existsSync(join(capture, path))).join(", ") || "-");
