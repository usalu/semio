/** 🧷️ Reads the checksummed compiler input records owned by a Cargo artifact in a private build lane. */
import { createHash } from "node:crypto";
import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { cargoDepInfoChecksumsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";

export type LocalCargoArtifact = {
  package_id: string;
  manifest_path: string;
  target: { src_path: string };
  filenames: string[];
};

const artifactExtension = /\.(?:rlib|rmeta|wasm|dylib|so|dll|exe)$/u;
const adjacentDepInfo = (file: string) => [file.replace(artifactExtension, "") + ".d", join(dirname(file), basename(file).replace(/^lib/u, "").replace(artifactExtension, "") + ".d")];

function ownedDepInfo(files: readonly string[], owners: readonly string[], target: string) {
  for (const file of new Set(files)) {
    if (!existsSync(file)) continue;
    const checksums = cargoDepInfoChecksumsV1(readFileSync(file, "utf8"));
    const candidates = owners.flatMap(base => {
      const resolved = checksums.map(row => ({ ...row, path: resolve(base, row.path.replace(/\\ /gu, " ")) }));
      if (!resolved.some(row => row.path === target)) return [];
      return [{ resolved, targetFirst: resolved[0]?.path === target, existing: resolved.filter(row => existsSync(row.path)).length }];
    });
    candidates.sort((left, right) => Number(right.targetFirst) - Number(left.targetFirst) || right.existing - left.existing);
    const best = candidates[0];
    if (!best) continue;
    const tied = candidates[1];
    if (tied && best.targetFirst === tied.targetFirst && best.existing === tied.existing && JSON.stringify(best.resolved) !== JSON.stringify(tied.resolved)) throw Error(`Ambiguous compiler source base for ${file}`);
    return best.resolved;
  }
}

async function fileHash(path: string) {
  const sha256 = createHash("sha256");
  for await (const chunk of Bun.file(path).stream()) sha256.update(chunk);
  return sha256.digest("hex");
}

export async function localCargoArtifactChecksums(unit: LocalCargoArtifact, cwd: string, lane: string, profile: string) {
  const target = resolve(cwd, unit.target.src_path);
  const owners = new Set<string>([cwd]);
  for (let owner = dirname(resolve(cwd, unit.manifest_path)); ; owner = dirname(owner)) {
    if (existsSync(join(owner, "Cargo.toml"))) owners.add(owner);
    if (dirname(owner) === owner) break;
  }
  const ownerPaths = [...owners];
  const adjacent = ownedDepInfo(unit.filenames.flatMap(adjacentDepInfo), ownerPaths, target);
  if (adjacent) return adjacent;
  const packageName = /#([^@]+)@/u.exec(unit.package_id)?.[1];
  const finalWasm = unit.filenames.find(file => dirname(file) === join(lane, "wasm32-wasip2", profile) && file.endsWith(".wasm"));
  if (!packageName || !finalWasm) throw Error(`No checksummed compiler record belongs to ${unit.target.src_path}`);
  const packageOutputs = join(lane, "build", "wasm32-wasip2", profile, "build", packageName);
  const emitted = statSync(finalWasm);
  const possibleCopies: { internal: string; own: NonNullable<ReturnType<typeof ownedDepInfo>> }[] = [];
  for (const fingerprint of readdirSync(packageOutputs, { withFileTypes: true })) {
    if (!fingerprint.isDirectory()) continue;
    const internal = join(packageOutputs, fingerprint.name, "out", basename(finalWasm));
    if (!existsSync(internal)) continue;
    const own = ownedDepInfo(adjacentDepInfo(internal), ownerPaths, target);
    if (!own) continue;
    const artifact = statSync(internal);
    if (artifact.dev === emitted.dev && artifact.ino !== 0 && artifact.ino === emitted.ino) return own;
    if (artifact.size === emitted.size && artifact.mtimeMs === emitted.mtimeMs) possibleCopies.push({ internal, own });
  }
  if (possibleCopies.length) {
    const emittedHash = await fileHash(finalWasm);
    let own: NonNullable<ReturnType<typeof ownedDepInfo>> | undefined;
    for (const candidate of possibleCopies) {
      if (await fileHash(candidate.internal) !== emittedHash) continue;
      if (own && JSON.stringify(own) !== JSON.stringify(candidate.own)) throw Error(`Ambiguous internal compiler output for ${finalWasm}`);
      own = candidate.own;
    }
    if (own) return own;
  }
  throw Error(`No internal compiler output matches ${finalWasm}`);
}
