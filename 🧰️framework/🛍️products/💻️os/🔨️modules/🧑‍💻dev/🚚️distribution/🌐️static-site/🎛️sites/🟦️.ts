import { lstat, readFile } from "node:fs/promises";
import { join } from "node:path";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };

const buildInputPath = new RegExp(schema.definitions.BuildInputPath.pattern, "u");

function inputStat(path: string) {
  return lstat(path).catch((error: NodeJS.ErrnoException) => {
    if (error.code === "ENOENT" || error.code === "ENOTDIR") return undefined;
    throw error;
  });
}

async function hasBuildInput(root: string, path: string): Promise<boolean> {
  const parts = path.split("/");
  for (const part of parts.slice(0, -1)) {
    root = join(root, part);
    if (!(await inputStat(root))?.isDirectory()) return false;
  }
  const file = await inputStat(join(root, parts.at(-1)!));
  return !!file?.isFile() && file.size > 0;
}

/** 📋️ Checks a distribution for every required regular file or one valid alternative per group. */
export async function verifyStaticSiteInputs(root: string, requiredFiles: readonly (string | readonly string[])[] = [], signal?: AbortSignal, requiredApps: readonly Readonly<{ descriptor: string; app: string }>[] = []): Promise<void> {
  const paths = requiredFiles.map(file => {
    const alternatives = typeof file === "string" ? [file] : file;
    for (const path of alternatives) {
      if (!buildInputPath.test(path)) throw new Error(`Invalid static site input path: ${path} / Ungültiger Eingabepfad für die statische Website: ${path}`);
    }
    return alternatives;
  });
  const missing = (await Promise.all(paths.map(async alternatives => {
    for (const path of alternatives) {
      signal?.throwIfAborted();
      if (await hasBuildInput(root, path)) return undefined;
    }
    return alternatives;
  }))).filter(alternatives => alternatives !== undefined);
  if (missing.length) {
    const list = (or: string) => missing.map(alternatives => alternatives.join(or)).join(", ");
    throw new Error(`Missing or empty static site build inputs: ${list(" or ")} / Fehlende oder leere Build-Eingaben für die statische Website: ${list(" oder ")}`);
  }
  for (const { descriptor, app } of requiredApps) {
    signal?.throwIfAborted();
    if (!buildInputPath.test(descriptor) || !app) throw new Error(`Invalid static site application requirement: ${descriptor}`);
    let value: unknown;
    try { if (await hasBuildInput(root, descriptor)) value = JSON.parse(await readFile(join(root, descriptor), { encoding: "utf8", signal })); } catch { signal?.throwIfAborted(); }
    const apps = (value as { manifest?: { apps?: unknown } } | undefined)?.manifest?.apps;
    if (!Array.isArray(apps) || !apps.some(row => row && typeof row === "object" && row.id === app)) throw new Error(`Missing static site application ${app} in ${descriptor} / Fehlende Anwendung ${app} in ${descriptor}`);
  }
}
