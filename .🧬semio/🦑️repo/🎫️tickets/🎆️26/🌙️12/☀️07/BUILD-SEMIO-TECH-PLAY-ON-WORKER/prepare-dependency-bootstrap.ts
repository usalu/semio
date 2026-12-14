import { createHash } from "node:crypto";
import { lstat, mkdir, readFile, symlink, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";

const operation = process.argv[2];
const stage = resolve(process.argv[3] ?? "");
const root = resolve(process.argv[4] ?? "");
if (!["prepare", "aliases"].includes(operation) || !stage.includes("/🗑️generated/") || !root)
  throw Error("Expected an operation, ticket-local generation and workspace");
const source = await readFile(join(root, "bun.lock"), "utf8");
const lock = Bun.JSONC.parse(source);
const typeScript = lock.packages.typescript;
if (!typeScript?.[0]?.startsWith("typescript@") || !typeScript[3]?.startsWith("sha512-"))
  throw Error("Locked TypeScript registry record required");
const dependencies = { typescript: typeScript[0].slice("typescript@".length) };

if (operation === "prepare") {
  const project = { name: "semio-dependency-bootstrap", private: true, dependencies };
  await mkdir(stage, { recursive: false });
  await writeFile(join(stage, "package.json"), JSON.stringify(project), { flag: "wx" });
  await writeFile(join(stage, "bun.lock"), JSON.stringify({
    lockfileVersion: lock.lockfileVersion, configVersion: lock.configVersion,
    workspaces: { "": { name: project.name, dependencies } }, packages: { typescript: typeScript }
  }), { flag: "wx" });
}

if (operation === "aliases") {
  let count = 0;
  for (const [name, record] of Object.entries(lock.packages)) {
    const locator = (record as string[])[0];
    if (!name.startsWith("@semio-tech/") || !locator?.startsWith(name + "@workspace:")) continue;
    const path = resolve(root, locator.slice((name + "@workspace:").length));
    const owner = relative(root, path);
    if (owner.startsWith("..") || isAbsolute(owner)) throw Error(`Invalid owner for ${name}`);
    const manifest = JSON.parse(await readFile(join(path, "package.json"), "utf8"));
    if (manifest.name !== name) throw Error(`Unexpected owner for ${name}`);
    const alias = join(stage, "node_modules", name);
    await mkdir(dirname(alias), { recursive: true });
    await symlink(path, alias, process.platform === "win32" ? "junction" : "dir");
    if (!(await lstat(alias)).isSymbolicLink()) throw Error(`Invalid alias for ${name}`);
    count++;
  }
  console.log(`Prepared ${count} workspace aliases from ${createHash("sha256").update(source).digest("hex")}`);
}
