import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { spawn } from "node:child_process";

const [launcher] = process.argv.slice(2);
assert(launcher, "Pass the executable for Inspector 2.19.0");
const target = JSON.parse(await readFile(".mcp.json", "utf8")).mcpServers.semio;
assert.equal(target.type, "stdio");
const child = spawn(process.execPath, [launcher, "--web", "--", target.command, ...target.args], {
  env: { ...process.env, ...target.env, HOST: "127.0.0.1" },
  stdio: "inherit",
});
for (const signal of ["SIGINT", "SIGTERM"]) process.on(signal, () => child.kill(signal));
process.exitCode = await new Promise((resolve, reject) => {
  child.on("error", reject);
  child.on("exit", code => resolve(code ?? 1));
});
