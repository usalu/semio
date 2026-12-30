import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const base = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const load = (path: string) => import(pathToFileURL(join(base, path)).href);
const { snapshotRunV1 } = await load("📸️snapshot/🟦️.ts");
const { snapshotTestRepoV1 } = await load("📸️snapshot/🧪️tests/🚪️gate/🟦️.ts");
const { default: observation } = await load("📥️source/🔬️observation/🔣️.json");
const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "s-"));
const root = join(folder, "live");
const entry = join(root, "door.mjs");
const notices: string[] = [];
try {
  const files = {
    "🧰️framework/a/x.ts": "export const x = 1;\n",
    "🧰️framework/a/y.ts": "export const y = 2;\n",
    "✏️s/Cargo.toml": "[workspace]\n",
    "package.json": "{}\n",
    "door.mjs": "process.exit(0)\n",
  };
  for (const [file, text] of Object.entries(files)) {
    const path = join(root, file);
    await mkdir(dirname(path), { recursive: true });
    await writeFile(path,text);
  }
  await snapshotRunV1({
    root, cwd: root, operation: ["typecheck"], mode: "root", entry,
    arguments: ["repo", "typecheck", "--no-importers", "🧰️framework/a/x.ts"],
    environment: { SEMIO_LANGUAGE: "en", SEMIO_SOURCE_SNAPSHOT_FRESH: "1",
      [observation.definitions.Worker.const.environment]: "1", SEMIO_TOOL_SOURCE_SNAPSHOT: process.execPath },
    lane: "h95",
  }, {
    repoCommand: snapshotTestRepoV1, base: join(folder, "base"), heavyMembers: ["🔌️plugins"],
    link: async () => {}, sleep: async () => {}, notice: (message: string) => notices.push(message),
  });
} catch (error) {
  console.error(error);
  console.error(notices);
} finally {
  await rm(folder, { recursive: true, force: true });
}
