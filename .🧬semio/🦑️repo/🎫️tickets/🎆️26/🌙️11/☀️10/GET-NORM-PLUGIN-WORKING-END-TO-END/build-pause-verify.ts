/** 🧾️ What the pause wrote is compared with what it must still hold: the replica can merge or double a file while the pause runs, and a hold does not protect it.
 *
 * The journals of a run (`<run>/undo/<step>`, and `<run>/generated/<step>` for what a command step rewrote) give each file its last expected hash and content.
 * `repair` writes that content back only where the live content is neither the one before the pause nor the expected one, and the replica recorded the path since the run began.
 */
import { createHash } from "node:crypto";
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

export type Kept = { path: string; before: string | null; after: string | null };
export type Expected = { path: string; before: string | null; after: string | null; step: string; copy: string };
export type Difference = { path: string; expected: string | null; live: string | null; why: string; repaired: boolean; accepted?: boolean; copy?: string };

export const sha = (path: string) => (existsSync(path) ? createHash("sha256").update(readFileSync(path)).digest("hex") : null);

/** 🤝️ Foreign versions and later edits the coordinator accepted: exactly this path with exactly this content; never repaired, and any other content counts again. */
export const ACCEPTED: ReadonlyMap<string, string> = new Map([
  ["🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧭️run/🧪️tests/🦀️.rs", "e582a7746826"],
  ["✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts", "7af1d0cc258a"],
  ["✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🎛️semantic.json", "d77bc3e0376d"],
  ["Cargo.lock", "041d178c0847"],
  ["🧰️framework/🔨️modules/🖱️ui/🧠️runtime/🧱️primitives/🧩️records/🦀️.rs", "26b41bfba097"],
  ["🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust/🦀️.rs", "0a91c3f800ef"],
]);

/** 📚️ Per file the hash before the first step and after the last one over `runs`, and every step that did not find what the step before it left. */
export function expected(runs: readonly string[]): { files: Map<string, Expected>; broken: Difference[] } {
  const entries = runs.flatMap((run) =>
    ["undo", "generated"].flatMap((kind) => {
      const folder = join(run, kind);
      return (existsSync(folder) ? readdirSync(folder) : [])
        .filter((step) => existsSync(join(folder, step, "manifest.json")))
        .map((step) => ({ step, folder: join(folder, step), ...(JSON.parse(readFileSync(join(folder, step, "manifest.json"), "utf8")) as { order: number; kept: Kept[] }) }));
    }),
  );
  const files = new Map<string, Expected>(), broken: Difference[] = [];
  for (const entry of entries.sort((a, b) => a.order - b.order))
    entry.kept.forEach((file, index) => {
      const held = files.get(file.path);
      if (held && held.after !== file.before) broken.push({ path: file.path, expected: held.after, live: file.before, why: `changed between the steps ${held.step} and ${entry.step}`, repaired: false });
      files.set(file.path, { path: file.path, before: held ? held.before : file.before, after: file.after, step: entry.step, copy: file.before === file.after ? (held?.copy ?? join(entry.folder, String(index))) : join(entry.folder, `${index}.after`) });
    });
  return { files, broken };
}

/** 🛰️ The paths the replica recorded since `since`: what it set aside below `.cache/f/lost` and the rows of its conflict events. */
export function replicaPaths(root: string, since: number): Set<string> {
  const paths = new Set<string>();
  const lost = join(root, ".cache/f/lost");
  for (const name of existsSync(lost) ? readdirSync(lost) : []) {
    const row = join(lost, name, ".lost.json");
    if (existsSync(row) && statSync(row).mtimeMs >= since) paths.add(JSON.parse(readFileSync(row, "utf8")).path);
  }
  const events = join(root, ".cache/f/conflicts/events.jsonl");
  for (const line of existsSync(events) ? readFileSync(events, "utf8").split("\n") : []) {
    if (!line.startsWith("{")) continue;
    const row = JSON.parse(line) as { atMs: number; path?: string };
    if (row.path && row.atMs >= since) paths.add(row.path);
  }
  return paths;
}

export function verify(runs: readonly string[], root: string, since: number, repair = false, accepted = ACCEPTED): { files: number; differences: Difference[] } {
  const { files, broken } = expected(runs);
  const replica = replicaPaths(root, since);
  const differences = [...files.values()].flatMap((file): Difference[] => {
    const live = sha(join(root, file.path));
    if (live === file.after) return [];
    if (live && accepted.has(file.path) && live.startsWith(accepted.get(file.path)!)) return [{ path: file.path, expected: file.after, live, why: `accepted foreign version, after ${file.step}`, repaired: false, accepted: true }];
    const why = live === file.before ? "back to the content before the pause" : replica.has(file.path) ? "the replica recorded this path" : "no replica record";
    const repaired = repair && live !== file.before && replica.has(file.path) && file.after !== null && sha(file.copy) === file.after;
    if (repaired) {
      mkdirSync(dirname(join(root, file.path)), { recursive: true });
      copyFileSync(file.copy, join(root, file.path));
    }
    return [{ path: file.path, expected: file.after, live, why: `${why}, after ${file.step}`, repaired, copy: existsSync(file.copy) ? file.copy : undefined }];
  });
  return { files: files.size, differences: [...broken, ...differences] };
}

/** 🗣️ One line for the whole comparison and one per difference, with both hashes; `ok` when nothing is left unrepaired. */
export function verdict({ files, differences }: ReturnType<typeof verify>): { ok: boolean; text: string } {
  const open = differences.filter((one) => !one.repaired && !one.accepted), accepted = differences.filter((one) => one.accepted).length;
  const rows = differences.map((one) => `  ${one.repaired ? "REPAIRED" : one.accepted ? "ACCEPTED" : "DIFFERS "} ${one.path}: expected ${one.expected?.slice(0, 12) ?? "absent"}, live ${one.live?.slice(0, 12) ?? "absent"} (${one.why})${one.copy && !one.repaired ? `; expected content: ${one.copy}` : ""}`);
  return { ok: !open.length, text: [`after-hashes: ${files} files compared, ${open.length} differ, ${differences.length - open.length - accepted} repaired, ${accepted} accepted`, ...rows].join("\n") };
}

/** 📓️ Takes over what a command step rewrote on purpose, except paths the replica recorded meanwhile, which stay expected as before. */
export function adopt(run: string, runs: readonly string[], root: string, step: string, since: number): number {
  const replica = replicaPaths(root, since);
  const folder = join(run, "generated", step);
  const kept = [...expected(runs).files.values()].filter((file) => sha(join(root, file.path)) !== file.after && !replica.has(file.path));
  mkdirSync(folder, { recursive: true });
  writeFileSync(join(folder, "manifest.json"), JSON.stringify({ order: Date.now() + process.hrtime()[1] / 1e9, kept: kept.map((file, index) => {
    const after = sha(join(root, file.path));
    if (after) copyFileSync(join(root, file.path), join(folder, `${index}.after`));
    return { path: file.path, before: file.after, after };
  }) }));
  return kept.length;
}
