import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport } from "@modelcontextprotocol/sdk/client/stdio.js";
import { collectSdkSurface, probeSdkReadSurface, verifySdkSurface } from "./sdk-current-surface.mjs";

const root = process.cwd();
const readme = "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/README.md";
const examples = readFileSync(readme, "utf8").split("### Worked client configs")[1].split("The `--scopes` names")[0];
const example = [...examples.matchAll(/```json\n([\s\S]*?)\n```/g)]
  .map(([, body]) => JSON.parse(body).mcpServers.semio)
  .find(config => config.env?.SEMIO_PLUGIN_CATALOG);
assert(example, "Expected the published native desktop configuration");

const workspace = mkdtempSync(join(import.meta.dirname, "🗑️generated", "desktop-"));
const absolute = value => value.replace("/Users/you/src/semio", root).replace("/Users/you/Documents/my-semio-space", workspace);
const command = process.env.SEMIO_OS_MCP_BIN ? resolve(process.env.SEMIO_OS_MCP_BIN)
  : `${absolute(example.command)}${process.platform === "win32" ? ".exe" : ""}`;
const env = Object.fromEntries(Object.entries(example.env).map(([name, value]) => [name, absolute(value)]));
env.S_AGENT_BRIDGE_DIR = join(workspace, "bridge");
const transport = new StdioClientTransport({ command, args: example.args.map(absolute), env, cwd: workspace, stderr: "inherit" });
const client = new Client({ name: "semio-desktop-config-verification", version: "1.0.0" });
const options = { timeout: 90_000 };

try {
  await client.connect(transport, options);
  assert.equal(client.getServerVersion()?.name, "semio");
  const surface = await collectSdkSurface(client, options);
  assert(surface.tools.includes("artifact_open") && surface.resources.includes("semio://capability"));
  if (process.argv.includes("--current-surface")) {
    verifySdkSurface(surface);
    await probeSdkReadSurface(client, options);
  }
  console.log(JSON.stringify({ executable: relative(root, command), server: client.getServerVersion(), surface }, null, 2));
} finally {
  await client.close();
  rmSync(workspace, { recursive: true, force: true });
}
