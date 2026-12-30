import { createHash } from "node:crypto";
import { createReadStream, lstatSync, realpathSync, readdirSync, rmSync, statfsSync } from "node:fs";
import { homedir } from "node:os";
import { join, resolve, sep } from "node:path";
import { claimLaneCollectionV1, lanePathsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";

const root = join(homedir(), "Library/Caches/semio/state/3f08bbea/b/r/m/u");
const lane = "p46878";
const paths = lanePathsV1(root, lane);
const options = process.argv.slice(2);
if (options.some((arg) => !["--apply", "--profile=release", "--old-library-files"].includes(arg)) || new Set(options).size !== options.length) {
  throw new Error("Usage: retire-note-native-intermediates.mjs [--profile=release] [--old-library-files] [--apply]");
}
const profile = options.includes("--profile=release") ? "release" : "debug";
const dir = join(paths.base, profile, "build");
const historical = join(paths.base, "t-ce555540", "wasm32-wasip2", "release", "semio_hub_note_component.wasm");
const prototype = "ee1d483a4a379b860f6b849a501811100d6ed5a9b7582118af681a7fd0e3cd04";
const free = () => {
  const stat = statfsSync(paths.base);
  return stat.bavail * stat.bsize;
};
const digest = async (path) => {
  const hash = createHash("sha256");
  for await (const chunk of createReadStream(path)) hash.update(chunk);
  return hash.digest("hex");
};
async function requirePrototype() {
  const res = await fetch("http://127.0.0.1:6083/site-release.json", { signal: AbortSignal.timeout(6000) });
  if (!res.ok || (await res.json()).artifact !== prototype) throw new Error("The current Pages proof is unavailable");
}
function checkIntermediates(directory, rootStat, fileCutoff, directoryCutoff) {
  const initial = lstatSync(directory);
  if (!initial.isDirectory() || initial.isSymbolicLink() || initial.dev !== rootStat.dev || initial.mtimeMs >= directoryCutoff) return undefined;
  const stack = [directory];
  let files = 0;
  let bytes = 0;
  while (stack.length) {
    const parent = stack.pop();
    for (const name of readdirSync(parent)) {
      const file = join(parent, name);
      const stat = lstatSync(file);
      if (stat.dev !== rootStat.dev || stat.isSymbolicLink() || stat.mtimeMs >= (stat.isDirectory() ? directoryCutoff : fileCutoff)) return undefined;
      if (stat.isDirectory()) stack.push(file);
      else {
        if (!stat.isFile() || /\.(?:wasm|mach-o|exe)$/u.test(file)) return undefined;
        files += 1;
        bytes += stat.blocks * 512;
      }
    }
  }
  return { files, bytes };
}

function whollyOwnedLibraries(device, cutoff) {
  const groups = new Map();
  const stack = [dir];
  while (stack.length) {
    const parent = stack.pop();
    for (const name of readdirSync(parent)) {
      const path = join(parent, name);
      const stat = lstatSync(path);
      if (stat.dev !== device || stat.isSymbolicLink()) continue;
      if (stat.isDirectory()) stack.push(path);
      else if (stat.isFile() && stat.mtimeMs < cutoff && parent.endsWith(sep + "out") && /^lib[\w-]+\.(?:rlib|rmeta)$/u.test(name)) {
        const row = groups.get(stat.ino) ?? { paths: [], links: stat.nlink, bytes: stat.blocks * 512 };
        row.paths.push(path);
        groups.set(stat.ino, row);
      }
    }
  }
  return [...groups.values()].filter((row) => row.paths.length === row.links);
}

const before = free();
if (before >= 8.5 * 2 ** 30) throw new Error("Disk space is above this ticket's recovery trigger");
const claim = claimLaneCollectionV1(root, lane, Date.now());
if (!claim) throw new Error("The old Note lane is held");
try {
  const info = lstatSync(dir);
  if (!info.isDirectory() || info.isSymbolicLink() || realpathSync(dir) !== dir || resolve(dir, "..", "..") !== paths.base || info.dev !== lstatSync(paths.base).dev || historical.startsWith(dir + sep)) {
    throw new Error("Refusing to retire a path outside the old Note build intermediates");
  }
  await requirePrototype();
  const linkedBefore = await digest(historical);
  const now = Date.now();
  const fileCutoff = now - 6 * 60 * 60 * 1000;
  const directoryCutoff = now - 2 * 60 * 60 * 1000;
  const packages = readdirSync(dir);
  const selected = [];
  const scope = { packages: 0, kept: 0, files: 0, bytes: 0 };
  const oldLibraries = options.includes("--old-library-files");
  if (oldLibraries) {
    for (const row of whollyOwnedLibraries(info.dev, fileCutoff)) {
      selected.push(...row.paths);
      scope.files += row.paths.length;
      scope.bytes += row.bytes;
    }
  } else {
  for (const name of packages) {
    const path = join(dir, name);
    const entry = checkIntermediates(path, info, fileCutoff, directoryCutoff);
    if (!entry?.files) continue;
    scope.files += entry.files;
    scope.bytes += entry.bytes;
    selected.push(path);
  }
  scope.packages = selected.length;
  scope.kept = packages.length - selected.length;
  }
  if (!selected.length) throw new Error("No old compiler intermediates were found");
  const apply = options.includes("--apply");
  if (apply) {
    for (const path of selected) rmSync(path, { recursive: !oldLibraries });
  }
  if (await digest(historical) !== linkedBefore) throw new Error("Historical linked output changed");
  await requirePrototype();
  console.log(JSON.stringify({ lane, profile, scope, apply, before, after: free(), historicalSha256: linkedBefore, prototype }));
} finally {
  claim.release();
}
