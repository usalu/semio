import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";

const stage = resolve(process.argv[2] ?? "");
const root = resolve(process.argv[3] ?? "");
if (!stage.includes("/🗑️generated/")) throw Error("A ticket-local generated directory is required");

const name = "@iarna/toml";
const lock = Bun.JSONC.parse(await readFile(join(root, "bun.lock"), "utf8"));
const record = lock.packages[name];
const prefix = name + "@";
if (!record?.[0]?.startsWith(prefix) || !record[3]?.startsWith("sha512-"))
  throw Error("The authored TOML lock record is required");
const dependencies = { [name]: record[0].slice(prefix.length) };
const project = { name: "semio-graph-bootstrap", private: true, dependencies };
const selected = {
  lockfileVersion: lock.lockfileVersion,
  configVersion: lock.configVersion,
  workspaces: { "": { name: project.name, dependencies } },
  packages: { [name]: record },
};

await mkdir(stage);
await writeFile(join(stage, "package.json"), JSON.stringify(project), { flag: "wx" });
await writeFile(join(stage, "bun.lock"), JSON.stringify(selected), { flag: "wx" });
