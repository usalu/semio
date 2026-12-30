import {createHash} from "node:crypto";
import {lstatSync,readFileSync} from "node:fs";
import {join} from "node:path";

const root = process.cwd();
const defaultPaths = ["🌎️hub/Cargo.toml", "🌎️hub/Cargo.lock", "🌎️hub/🧩️compositions/🧩️puzzle/📦️packages/🦀️rust/📋️project.json"];
const selected = process.argv.slice(2);
const paths = selected.length ? selected : defaultPaths;
const digests = new Map<string,{identity:string;hash:string}>();
const state = () => paths.map(path => {
  const absolute = join(root, path);
  const stat = lstatSync(absolute, {throwIfNoEntry: false});
  let sha256: string | null = null;
  if (selected.length && stat?.isFile()) {
    const identity = [stat.dev, stat.ino, stat.mtimeMs, stat.size].join(":");
    let mark = digests.get(path);
    if (mark?.identity !== identity) {
      try {
        mark = {identity,hash:createHash("sha256").update(readFileSync(absolute)).digest("hex")};
        digests.set(path,mark);
      } catch {
        digests.delete(path);
        mark = undefined;
      }
    }
    sha256 = mark?.hash ?? null;
  }
  return {path, inode: stat?.ino ?? null, modified: stat?.mtimeMs ?? null, ...(selected.length ? {sha256} : {})};
});

let prior = JSON.stringify(state());
console.log(JSON.stringify({event: "observed", at: new Date().toISOString(), paths: JSON.parse(prior)}));
const deadline = Date.now() + 1_200_000;
const shutdown = new AbortController();
process.once("SIGINT", () => shutdown.abort());
process.once("SIGTERM", () => shutdown.abort());
while (!shutdown.signal.aborted && Date.now() < deadline) {
  await Bun.sleep(400);
  const current = state();
  const next = JSON.stringify(current);
  if (next === prior) continue;
  prior = next;
  const at = new Date().toISOString();
  const parent = lstatSync(join(root, "🌎️hub"), {throwIfNoEntry: false});
  const census = current.some(row => row.inode === null) && process.platform !== "win32"
    ? Bun.spawnSync(["ps", "-axo", "pid,ppid,stat,comm"], {timeout: 1500}).stdout.toString().split("\n")
      .filter(row => /(?:repo|bun|cargo|rustc|bash|python|sandbox|replica|semio|reap)/iu.test(row))
    : [];
  console.log(JSON.stringify({event: "changed", at, parentModified: parent?.mtimeMs ?? null, paths: current, census}));
  if (current.every(row => row.inode === null)) break;
}
