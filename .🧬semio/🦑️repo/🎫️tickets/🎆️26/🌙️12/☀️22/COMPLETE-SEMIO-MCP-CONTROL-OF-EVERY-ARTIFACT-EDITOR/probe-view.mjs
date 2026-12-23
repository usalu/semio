/** 🎥️ Reproduces view_apply of the published interactionSelect and setCamera verbs on a note: node probe-view.mjs <gateway> <folder> <location manifest> */
import { mkdirSync, readFileSync } from "node:fs";
import { openSemio } from "./mcp-client.mjs";
const [gateway, folder, models] = process.argv.slice(2);
process.env.SEMIO_MCP_COMPONENT_MODELS = readFileSync(models, "utf8");
mkdirSync(folder, { recursive: true });
const s = await openSemio(folder, folder + ".stderr.log", { gateway, startupMs: 600000 });
const call = async (name, args) => {
  const started = Date.now();
  const r = await s.client.callTool({ name, arguments: args }, undefined, { timeout: 600000 });
  console.log(name, args.verbId ?? "", `${Date.now() - started} ms`, JSON.stringify(r.structuredContent).slice(0, r.isError ? 700 : 200));
  return r.structuredContent;
};
await call("artifact_create", { artifactId: "probe-view", kind: "note.document" });
await call("artifact_open", { artifactId: "probe-view" });
const items = [];
for (let cursor; ; ) {
  const got = await call("view_get", { artifactRef: "probe-view", locale: "en", facets: ["verbs"], ...(cursor ? { cursor } : {}) });
  items.push(...got.verbs.items);
  cursor = got.verbs.nextCursor;
  if (!cursor) break;
}
console.log(items.filter(v => /interactionSelect|setCamera/.test(v.verbId)).map(v => [v.verbId, v.framework, v.kind, v.audience]).join(" | "));
for (const verb of items.filter(v => /interactionSelect$|setCamera$/.test(v.verbId))) {
  const input = verb.verbId.endsWith("interactionSelect") ? { domainId: "blocks", targets: "[]", merge: "replace" } : { camera: { x: 1, y: 2, zoom: 1.5 } };
  await call("view_apply", { artifactRef: "probe-view", locale: "en", verbId: verb.verbId, input });
}
await s.close();
