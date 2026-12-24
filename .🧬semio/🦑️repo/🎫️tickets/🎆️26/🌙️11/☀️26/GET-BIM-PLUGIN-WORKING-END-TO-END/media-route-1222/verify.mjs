/** 🔬️ Resolves the missing imports through Vite's own plugin container and dependency scan, with the hook on. usage: bun verify.mjs <scratch directory> */
import { createRequire } from "node:module";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = here.slice(0, here.indexOf("/.🧬semio/"));
const scratch = process.argv[2];
const require = createRequire(join(root, "package.json"));
const { createServer } = await import(pathToFileURL(join(dirname(require.resolve("vite/package.json")), "dist/node/index.js")).href);
const react = (await import(pathToFileURL(join(dirname(require.resolve("@vitejs/plugin-react/package.json")), "dist/index.js")).href)).default;
const elements = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🖼️media-clipboard");
const cases = [
  ["route", join(elements, "🟦️.ts"), "./🧭️route/🟦️.ts"],
  ["pressure", join(root, "🧰️framework/🔨️modules/🔲️pixels/✍️editing/🟦️.ts"), "../🖊️pressure/🟦️.ts"],
];
const tree = join(scratch, "tree/🧱️elements/🛠️ShellHelpers/🖼️media-clipboard");
rmSync(join(scratch, "tree"), { recursive: true, force: true });
mkdirSync(join(tree, "🧭️route"), { recursive: true });
writeFileSync(join(tree, "🟦️.ts"), 'import * as real from "./🧭️route/🟦️.ts";\nexport const seen = real;\n');

async function serve(entries, base) {
  const server = await createServer({ configFile: false, root: base, logLevel: "warn", cacheDir: join(scratch, "cache"), appType: "custom", plugins: [react()], server: { middlewareMode: true, hmr: false, ws: false, watch: null }, optimizeDeps: { entries, force: true } });
  const environment = server.environments.client;
  await environment.depsOptimizer?.init?.();
  await (environment.depsOptimizer?.scanProcessing ?? new Promise((done) => setTimeout(done, 30_000)));
  return { server, container: environment.pluginContainer, environment };
}
const short = (id) => (id ? id.slice(root.length + 1) || id : String(id));

const live = await serve(cases.map(([, importer]) => importer), root);
for (const [name, importer, source] of cases) console.log(name, "resolves to", short((await live.container.resolveId(source, importer))?.id));
const served = await live.environment.transformRequest("/@fs" + cases[0][1]);
console.log("served importer points at the stand-in:", decodeURI(served.code).includes("media-route-1222/route.ts"));
await live.server.close();

const real = async () => {
  const run = await serve([join(tree, "🟦️.ts")], join(scratch, "tree"));
  const id = (await run.container.resolveId("./🧭️route/🟦️.ts", join(tree, "🟦️.ts")))?.id;
  await run.server.close();
  return id;
};
console.log("scratch tree without the real file:", (await real())?.endsWith("media-route-1222/route.ts") ? "stand-in" : "not the stand-in");
writeFileSync(join(tree, "🧭️route/🟦️.ts"), "export const real = 1;\n");
console.log("scratch tree with the real file:", (await real())?.startsWith(join(scratch, "tree")) ? "real file" : "not the real file");
