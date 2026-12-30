/** 🧰️ Provisions the pinned IndexedDB test implementation in generated ticket storage. */
import {copyFile, mkdir, mkdtemp, rename, rm} from "node:fs/promises";
import {join} from "node:path";
import {pathToFileURL} from "node:url";

const generated = join(import.meta.dirname, "🗑️generated");
const directory = join(generated, "recovery-idb-pinned");
const packageEntry = "node_modules/fake-indexeddb/build/esm/index.js";
const entry = join(directory, packageEntry);

async function provision(): Promise<void> {
  await mkdir(generated, {recursive: true});
  const pending = await mkdtemp(join(generated, "idb-"));
  try {
    await Promise.all([
      copyFile(join(import.meta.dirname, "recovery-idb-package.json"), join(pending, "package.json")),
      copyFile(join(import.meta.dirname, "recovery-idb-bun.lock"), join(pending, "bun.lock")),
    ]);
    const install = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", "install", "--frozen-lockfile", "--cwd", pending], {
      cwd: import.meta.dirname, stdin: "ignore", stdout: "inherit", stderr: "inherit",
    });
    const code = await install.exited;
    if (code !== 0 || !await Bun.file(join(pending, packageEntry)).exists()) throw Error(`Pinned IndexedDB test setup failed with status ${code}`);
    try {await rename(pending, directory);} catch (error) {
      if (!await Bun.file(entry).exists()) throw error;
    }
  } finally {await rm(pending, {recursive: true, force: true});}
}

/** 🧪️ Loads the independent test database implementation without changing the app's dependencies. */
export async function recoveryIndexedDbV1(): Promise<{IDBFactory: typeof IDBFactory; IDBKeyRange: typeof IDBKeyRange; indexedDB: IDBFactory}> {
  if (!await Bun.file(entry).exists()) await provision();
  return import(pathToFileURL(entry).href);
}
