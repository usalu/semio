/** 🗜️ Provides independent ZIP fixture bytes without a preexisting generated directory. */
import { execFile } from "node:child_process";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join, resolve } from "node:path";
import { promisify } from "node:util";

export async function prepareUnicodePathFixtures(capture) {
  if (capture) return { directory: resolve(capture), close: async () => {} };
  const generated = join(import.meta.dirname, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const directory = await mkdtemp(join(generated, "zip-unicode-path-"));
  const close = () => rm(directory, { recursive: true, force: true });
  try {
    await promisify(execFile)("repo", [
      "tools", "exec", "--light", "python", "--",
      join(import.meta.dirname, "ifc-zip-unicode-path-oracle.py"),
    ], { env: { ...process.env, IFC_CAPTURE_DIR: directory } });
  } catch (error) {
    await close();
    throw error;
  }
  return { directory, close };
}
