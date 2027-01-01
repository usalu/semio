/** 🧾️ The cheap check of the gate (`gateNamedMissingV1`) against the sets that really left and shut something: each against live as it stood in the moment before (`live-of-a-minute.py`), with the texts of the store. Prints for each set what is named, fresh and not, whether it holds what had to be named, and the seconds. Nothing is written, no machine is asked.
 *
 * usage: nice -n 10 bun real-sets.ts <corpus.json> <views folder> <stage>[,<stage>] [<findings.json>]   exit 0: every set is stopped by the right name
 * @see ./morning-sets-2027-01-01.json */
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, statSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { homedir, tmpdir } from "node:os";
import { dirname, join, posix, resolve } from "node:path";

const live = resolve(import.meta.dir, "../../../../../../.."), BLOBS = "/Users/Shared/semio-store/v1/blobs", [corpus, views, stages] = process.argv.slice(2) as [string, string, string];
const trees = stages.split(",").map((name) => join(homedir(), ".local/share/semio", name, "tree")), sourceOf = (path: string) => [...trees.map((tree) => join(tree, path)), join(live, path)].find((file) => existsSync(file));
const ENTRY = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️change-group/🚦️gate/🧩️named/🟦️.ts";
const lay = (): string => {
  const out = realpathSync(mkdtempSync(join(tmpdir(), "semio-named-"))), todo = [ENTRY], seen = new Set(todo), own = (path: string) => path.includes("🤝️shared-worktree/") || trees.some((tree) => existsSync(join(tree, path)));
  while (todo.length) {
    const path = todo.pop()!;
    let text = readFileSync(sourceOf(path)!, "utf8");
    if (/\.(?:ts|mjs)$/u.test(path)) text = text.replace(/((?:\bfrom\s*|\bimport\s*\(\s*)["'])(\.\.?\/[^"']+)(["'])/gu, (whole, head: string, name: string, tail: string) => {
      const next = posix.normalize(posix.join(posix.dirname(path), name));
      if (!sourceOf(next)) return whole;
      if (!own(next)) return head + join(live, next) + tail;
      if (!seen.has(next)) { seen.add(next); todo.push(next); }
      return whole;
    });
    text = text.replace(/(\bfrom\s*["'])(typescript|@[\w-]+\/[\w-]+)(["'])/gu, (_, head: string, name: string, tail: string) => head + Bun.resolveSync(name, dirname(join(live, path))) + tail);
    mkdirSync(dirname(join(out, path)), { recursive: true });
    writeFileSync(join(out, path), text);
  }
  return out;
};
const { gateNamedMissingV1 } = await import(join(lay(), ENTRY));
const blob = (sum: string): string | undefined => { const file = join(BLOBS, sum.slice(0, 2), sum); return existsSync(file) ? readFileSync(file, "utf8") : undefined; };
const locks = spawnSync("git", ["-C", live, "-c", "core.quotepath=off", "ls-files", "-z", "--", "*Cargo.lock"], { encoding: "utf8", maxBuffer: 1 << 28, env: { ...process.env, GIT_OPTIONAL_LOCKS: "0" } }).stdout.split("\0").filter(Boolean);
let bad = 0;
const all: unknown[] = [];
for (const row of JSON.parse(readFileSync(corpus, "utf8")).cases) {
  const over: Record<string, string | null> = JSON.parse(readFileSync(join(views, row.name + ".json"), "utf8"));
  const has = (path: string): boolean => path in over ? over[path] !== null : existsSync(join(live, path)) && statSync(join(live, path)).isFile();
  const text = (path: string): string | undefined => !has(path) ? undefined : path in over ? blob(over[path]!) : readFileSync(join(live, path), "utf8");
  const set = new Map<string, string | null>(row.files.map((file: any) => [file.path, file.operation === "put" ? blob(file.sha256)! : null])), started = performance.now();
  const found = gateNamedMissingV1({ has, text, locks: () => locks.filter(has) }, set), fresh = found.filter((one: any) => one.fresh), seconds = (performance.now() - started) / 1000;
  const missed = row.mustName.filter((name: string) => !fresh.some((one: any) => one.path?.includes(name) || one.name?.includes(name)));
  if (missed.length) bad++;
  all.push({ name: row.name, sender: row.sender, set: row.set, files: set.size, seconds, fresh, members: [...set.keys()] });
  console.log(`${missed.length ? "MISSES" : "stops "} ${row.name} (${row.sender}, ${row.at.slice(11)}), ${set.size} files, ${seconds.toFixed(1)} s: ${fresh.length} fresh, ${found.length - fresh.length} old${missed.length ? " | NOT NAMED: " + missed.map((name: string) => name.slice(-60)).join(", ") : ""}`);
  for (const one of fresh.slice(0, 12)) console.log(`     ${one.kind} ${one.file.slice(-58)}:${one.line} → ${one.name.slice(-50)} ${one.path && one.path !== one.name ? "| " + one.path.slice(-60) : ""}`);
}
if (process.argv[5]) writeFileSync(process.argv[5], JSON.stringify(all));
process.exit(bad ? 1 : 0);
