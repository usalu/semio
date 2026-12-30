import { mkdir, writeFile } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const folder = fileURLToPath(new URL("./🗑️generated/offline-api-deps/", import.meta.url));
await mkdir(folder, { recursive: true });
await writeFile(new URL("./🗑️generated/offline-api-deps/package.json", import.meta.url), JSON.stringify({ name: "ticket-offline-api-tests", private: true, dependencies: { "fake-indexeddb": "6.2.4" } }, null, 2) + "\n");
const result = spawnSync("repo", ["tools", "exec", "--light", "bun", "--", "install", "--cwd", folder, "--ignore-scripts"], { stdio: "inherit" });
if (result.status !== 0) process.exitCode = result.status ?? 1;
