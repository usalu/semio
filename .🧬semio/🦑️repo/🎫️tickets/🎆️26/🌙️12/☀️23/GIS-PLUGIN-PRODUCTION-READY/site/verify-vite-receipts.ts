/** 🔎️ Read-only inventory of the two authored GIS Vite artifact manifests. */
import { createHash } from "node:crypto";
import { lstat, readdir, readFile } from "node:fs/promises";
import { join, relative, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const adapter = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/👓️reading/📥️inspection/🟦️.ts";
const { readRepositoryArtifactManifestV1 } = await import(pathToFileURL(resolve(adapter)).href);
const manifestFile = ".semio-artifact.json";

export async function inspect(root: string, owner: string) {
  const path = resolve(root);
  const manifestPath = join(path, manifestFile);
  const stat = await lstat(manifestPath);
  if (!stat.isFile() || stat.nlink !== 1 || stat.size > 16_777_216) {
    throw Error("Regular bounded artifact manifest required");
  }
  const bytes = await readFile(manifestPath);
  const expected: string[] = readRepositoryArtifactManifestV1(JSON.parse(bytes.toString("utf8")), owner, 131_072);
  const found: string[] = [];

  async function walk(directory: string): Promise<void> {
    for (const entry of await readdir(directory)) {
      const file = join(directory, entry);
      const entryStat = await lstat(file);
      if (entryStat.isDirectory()) {
        await walk(file);
        continue;
      }
      if (!entryStat.isFile() || entryStat.nlink !== 1) throw Error(`Non-regular artifact: ${file}`);
      const name = relative(path, file).replaceAll("\\", "/");
      if (name !== manifestFile) found.push(name);
    }
  }

  await walk(path);
  found.sort();
  if (found.length !== expected.length || found.some((name, index) => name !== expected[index])) {
    throw Error(`Artifact inventory differs from manifest: ${owner}`);
  }
  if (!expected.includes("index.html")) throw Error(`Missing route entry: ${owner}`);

  return {
    path,
    owner,
    files: expected.length,
    manifestSha256: createHash("sha256").update(bytes).digest("hex"),
  };
}

if (import.meta.main) {
  const [map, terrain, extra] = process.argv.slice(2);
  if (!map || !terrain || extra) throw Error("Usage: verify-vite-receipts.ts <gis2d-out> <gis3d-out>");
  if (resolve(map) === resolve(terrain)) throw Error("Distinct variant paths required");
  const results = await Promise.all([
    inspect(map, "os-dev:gis2d:react"),
    inspect(terrain, "os-dev:gis3d:react"),
  ]);
  console.log(JSON.stringify(results, null, 2));
}
