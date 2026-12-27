import { expect, test } from "bun:test";
import { createServer } from "vite";
import { fileURLToPath } from "node:url";
import fixture from "./🔣️.json" with { type: "json" };
import { activeRendererPathV1 } from "../../🏗️builder/🌐️vite/🖥️renderer.ts";

const root = fileURLToPath(new URL("../..", import.meta.url));
for (const row of fixture) test(`Vite resolves only the ${row.renderer} renderer`, async () => {
  const selected = activeRendererPathV1(root, row.renderer);
  const resolved: string[] = [];
  expect(selected.endsWith(row.selected)).toBe(true);
  const server = await createServer({
    configFile: false, root, server: { middlewareMode: true }, optimizeDeps: { noDiscovery: true, include: [] },
    resolve: { alias: [{ find: "virtual:semio-active-renderer", replacement: selected }] },
    plugins: [{ name: "renderer-isolation-oracle", enforce: "pre", resolveId(id) {
      resolved.push(id);
      if (id === row.excluded) throw new Error(`unselected renderer resolved: ${id}`);
      if (id.startsWith("@semio-tech/")) return `\0oracle:${id}`;
    }, load(id) { if (id.startsWith("\0oracle:")) return "export default {}"; } }],
  });
  try {
    expect(await server.transformRequest("/🟦️.ts")).not.toBeNull();
    expect(await server.transformRequest(`/@fs/${selected}`)).not.toBeNull();
    expect(resolved).toContain(row.backend);
  } finally { await server.close(); }
});
