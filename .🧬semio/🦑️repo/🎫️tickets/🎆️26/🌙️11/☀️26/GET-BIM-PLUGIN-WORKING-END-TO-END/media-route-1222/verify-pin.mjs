/** 🧷️ Serves snapshot files through Vite with the hook on and counts imports that leave the snapshot. usage: bun verify-pin.mjs <snapshot> <scratch directory> */
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { pathToFileURL } from "node:url";
import { liveRoot } from "./pin-snapshot.mjs";

const [snapshot, scratch] = process.argv.slice(2);
const require = createRequire(join(liveRoot, "package.json"));
const { createServer } = await import(pathToFileURL(join(dirname(require.resolve("vite/package.json")), "dist/node/index.js")).href);
const react = (await import(pathToFileURL(join(dirname(require.resolve("@vitejs/plugin-react/package.json")), "dist/index.js")).href)).default;
const server = await createServer({ configFile: false, root: snapshot, logLevel: "warn", cacheDir: join(scratch, "pin-cache"), appType: "custom", plugins: [react()], server: { middlewareMode: true, hmr: false, ws: false, watch: null }, optimizeDeps: { noDiscovery: true, include: [] } });
for (const file of ["/🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🟦️.ts", "/🧰️framework/🔨️modules/🖱️ui/🧱️elements/🐚️ShellScope/🟦️.tsx"]) {
  const code = decodeURI((await server.environments.client.transformRequest(file)).code);
  const imports = [...code.matchAll(/from "([^"]+)"/g)].map((match) => match[1]);
  console.log(file.split("/").at(-2), "imports", imports.length, "into the live tree", imports.filter((path) => path.startsWith("/@fs" + liveRoot + "/") && !path.includes("/.cache/") && !path.includes("/node_modules/")).length);
}
await server.close();
