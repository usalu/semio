/** 🔭️ Lists tools, resources, templates and prompts of a gateway binary over stdio: node probe-list.mjs <gateway> <folder> <out.json> */
import { writeFileSync, mkdirSync } from "node:fs";
import { openSemio } from "./mcp-client.mjs";
const [gateway, folder, out] = process.argv.slice(2);
mkdirSync(folder, { recursive: true });
const s = await openSemio(folder, out + ".stderr.log", { gateway, startupMs: 120000 });
const safe = async f => { try { return await f(); } catch (e) { return { error: String(e.message ?? e) }; } };
const data = {
  server: s.server,
  capabilities: s.client.getServerCapabilities(),
  instructions: s.client.getInstructions?.(),
  tools: [...s.tools.values()],
  resources: await safe(() => s.client.listResources()),
  templates: await safe(() => s.client.listResourceTemplates()),
  prompts: await safe(() => s.client.listPrompts()),
};
writeFileSync(out, JSON.stringify(data, null, 1));
console.log(data.tools.length, "tools:", data.tools.map(t => t.name).join(" "));
console.log("caps", JSON.stringify(data.capabilities));
console.log("resources", JSON.stringify(data.resources.resources?.map(r => r.uri) ?? data.resources));
console.log("templates", JSON.stringify(data.templates.resourceTemplates?.map(r => r.uriTemplate) ?? data.templates));
console.log("prompts", JSON.stringify(data.prompts.prompts?.map(r => r.name) ?? data.prompts));
await s.close();
