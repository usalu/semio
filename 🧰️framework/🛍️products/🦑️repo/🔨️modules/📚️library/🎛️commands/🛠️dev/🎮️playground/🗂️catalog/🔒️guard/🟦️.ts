import { createHash } from "node:crypto";
import { lstatSync } from "node:fs";
import { join, resolve } from "node:path";
import { withArtifactReadFileSyncV1, type ArtifactReadFileIdentityV1 } from "../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts";
import descriptorSchema from "../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🧬️schema/🔣️.json" with { type: "json" };
import { REVISION_POLICY_V1 } from "../../../../../🏗️build/📥️inputs/🔏️revision/🟨️.mjs";
import { GENERATED_CATALOG_PROJECTION, GENERATED_PLAYGROUNDS_PROJECTION, GENERATED_PLUGINS_PROJECTION } from "../../../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts";
import { CATALOG_RECEIPT_FILE } from "../../../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🧾️catalog-receipt/🟦️.ts";
import { playgroundCatalogCurrentV1 } from "../🔄️refresh/🟦️.ts";

const sessionReceipt = ".semio-artifact.json";
const catalogFiles = [
  GENERATED_CATALOG_PROJECTION,
  GENERATED_PLAYGROUNDS_PROJECTION,
  GENERATED_PLUGINS_PROJECTION,
  CATALOG_RECEIPT_FILE,
  "📣️publication.json",
  "🦀️catalog.json",
];

function statIdentity({dev,ino,mode,size,mtimeNs,ctimeNs}:ArtifactReadFileIdentityV1) {
  return [dev, ino, mode, size, mtimeNs, ctimeNs].join(":");
}

function observePath(path: string) {
  if (path !== resolve(path) || path.length > REVISION_POLICY_V1.maximumPathUnits) {
    throw Error("Exact bounded browser build input required");
  }
  const stat = lstatSync(path, { bigint: true });
  if (stat.isSymbolicLink() || (!stat.isFile() && !stat.isDirectory())) {
    throw Error("Regular browser build input required");
  }
  return { directory: stat.isDirectory(), identity: statIdentity(stat) };
}

function fileRevision(path: string): string {
  const before = observePath(path);
  if (before.directory) throw Error("Regular browser build input file required");
  const sha256 = withArtifactReadFileSyncV1(path, () => {}, file => {
    const initial = file.stat();
    if (initial.size > BigInt(REVISION_POLICY_V1.maximumSourceBytes)) throw Error("Browser build input exceeds the file limit");
    const identity = statIdentity(initial);
    const size = Number(initial.size);
    const buffer = Buffer.allocUnsafe(Math.min(size, descriptorSchema.definitions.SynchronousProtocol.const.maximumReadBytes));
    const hash = createHash("sha256");
    for (let offset = 0; offset < size;) {
      const read = file.read(buffer, 0, Math.min(buffer.length, size - offset), offset);
      if (read === 0) throw Error("Browser build input ended while reading");
      hash.update(buffer.subarray(0, read));
      offset += read;
    }
    if (statIdentity(file.stat()) !== identity) throw Error("Browser build input changed while reading");
    return identity + ":" + hash.digest("hex");
  });
  if (observePath(path).identity !== before.identity) throw Error("Browser build input changed after reading");
  return `${before.identity}:${sha256}`;
}

/** 🪪 Captures input files and the original receipt of any held session directory. */
export function captureCatalogGuardV1(paths: readonly string[]): () => void {
  const rows = [...new Set(paths)].map(path => {
    const { directory, identity } = observePath(path);
    const file = directory ? join(path, sessionReceipt) : path;
    return { path, identity, file, revision: fileRevision(file) };
  });
  const check = () => {
    for (const { path, identity, file, revision } of rows) {
      if (observePath(path).identity !== identity || fileRevision(file) !== revision) {
        throw Error(`Browser build input changed: ${path}`);
      }
    }
  };
  check();
  return check;
}

/** 📎 Requires the selected generated catalog and its observed inputs throughout the browser build. */
export async function withObservedBrowserCatalogV1<T>(
  workspace: string,
  catalog: string,
  body: (recheck: () => Promise<void>) => Promise<T>,
): Promise<T> {
  const root = observePath(catalog);
  if (!root.directory) throw Error("Browser catalog directory required");
  const checkFiles = captureCatalogGuardV1(catalogFiles.map(file => join(catalog, file)));
  const recheck = async () => {
    checkFiles();
    if (observePath(catalog).identity !== root.identity || !await playgroundCatalogCurrentV1(workspace, catalog)) {
      throw Error("Browser build catalog changed or its source receipt is stale");
    }
    checkFiles();
    if (observePath(catalog).identity !== root.identity) throw Error("Browser build catalog directory changed");
  };
  await recheck();
  const result = await body(recheck);
  await recheck();
  return result;
}

/** 🔐 Holds the chosen session receipt and contribution around the original catalog recheck. */
export async function withObservedBrowserSessionV1<T>(
  paths: readonly string[],
  checkInputs: () => Promise<void>,
  matches: () => Promise<boolean>,
  body: (recheck: () => Promise<void>) => Promise<T>,
): Promise<T> {
  const checkFiles = captureCatalogGuardV1(paths);
  const recheck = async () => {
    checkFiles();
    await checkInputs();
    if (!await matches()) throw Error("Browser session no longer matches its catalog");
    checkFiles();
  };
  await recheck();
  const result = await body(recheck);
  await recheck();
  return result;
}
