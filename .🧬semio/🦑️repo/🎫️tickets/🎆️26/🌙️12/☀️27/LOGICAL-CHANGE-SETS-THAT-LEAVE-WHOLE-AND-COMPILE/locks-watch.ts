/** 👀️ The watcher over live's Cargo locks, on the gate's own lock reader (no Cargo, no compile, nothing written but its log and state). Each round reads every workspace with a lock; a change counts only when a second reading agrees. Beside the gate's reading (a line the lock lacks) it names a line the lock has and no manifest declares, so a lock that arrived before its manifest is seen too. One JSON line per change goes to `locks-watch.jsonl`: `misfit` (lock, manifest, missing line, and the machine and minute of the journal entry that first brought the content the manifest or the lock holds now, the later of the two), `fits` when a lock fits again, `not judged` once for a lock reading cannot vouch for. The state file keeps a restart from repeating them.
 * A loop keeps only the clock: every round is a process of its own that ends.
 *
 * usage: nice -n 10 bun locks-watch.ts (--once | --hours=<n>) [--every=600] [--wait=60] [--root=<tree>] [--state=<file>] [--log=<file>] [--journals=<origins folder>]
 * @see ./locks-watch-2026-12-31.md */
import { spawnSync } from "node:child_process";
import { closeSync, existsSync, openSync, readdirSync, readFileSync, readSync, renameSync, appendFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, posix, resolve } from "node:path";

const argument = (name: string, otherwise: string): string => process.argv.find((word) => word.startsWith(`--${name}=`))?.slice(name.length + 3) ?? otherwise;
const live = resolve(import.meta.dir, "../../../../../../.."), root = argument("root", live), stateFile = argument("state", join(import.meta.dir, "locks-watch-state.json")), logFile = argument("log", join(import.meta.dir, "locks-watch.jsonl")), origins = argument("journals", "/Users/Shared/semio-store/v1/origins");
const every = Number(argument("every", "600")), wait = Number(argument("wait", "60")), hours = Number(argument("hours", "0"));
const UNJUDGED = new Set([
  "✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation", "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling", "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio", "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly",
  "✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note", "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd", "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🤖️journey-driver/📦️packages/🦀️rust",
]);
const NO_INDEX = "no index on the hub holds all its outside packages (unjudged-locks-2026-12-31.md)";

type Gap = Readonly<{ manifest: string; lock: string; line: string }>;
type Reading = Readonly<{ gaps: readonly Gap[]; unread?: string }>;
type State = { misfits: Record<string, string[]>; unjudged: Record<string, string> };

const stamp = (atMs: number): string => { const at = new Date(atMs), two = (value: number) => String(value).padStart(2, "0"); return `${two(at.getDate())} ${two(at.getHours())}:${two(at.getMinutes())}:${two(at.getSeconds())}`; };
const say = (row: Record<string, unknown>): void => appendFileSync(logFile, JSON.stringify({ at: stamp(Date.now()), ...row }) + "\n");
const peakMiB = (): number => { const raw = process.resourceUsage().maxRSS; return Math.round(raw / (raw > 1 << 24 ? 1 << 20 : 1 << 10)); };

const reader = async (): Promise<any> => {
  const inside = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️change-group/🚦️gate/🦀️crates/🟦️.ts";
  const staged = join(homedir(), ".local/share/semio/gate-checks-by-carried-source-stage/tree", inside), source = existsSync(join(live, inside)) ? join(live, inside) : staged;
  const parser = "const parsedOnce=new Map();const runtimeParseTomlV1=(text)=>{if(text.includes('[[package]]'))return Bun.TOML.parse(text);let held=parsedOnce.get(text);if(held===undefined)parsedOnce.set(text,held=Bun.TOML.parse(text));return held;};";
  Bun.plugin({ name: "watch-reader", setup(build) {
    build.onLoad({ filter: new RegExp("^" + source.replace(/[.*+?^${}()|[\]\\]/g, "\\$&") + "$") }, () => ({ loader: "ts", contents: readFileSync(source, "utf8")
      .replace(/^import \{runtimeParseTomlV1\}.*$/m, parser)
      .replace(/^import \{rustGraphOfIndexV1.*$/m, "const rustGraphOfIndexV1=undefined;")
      .replace(/from "(\.[^"]+)"/g, (_, path) => `from ${JSON.stringify(join(live, dirname(inside), path))}`) }));
  } });
  return import(source);
};

const workspaces = (): string[] => {
  const git = existsSync(join(root, ".git")) ? spawnSync("git", ["-C", root, "ls-files", "-z", "--", "Cargo.lock", "**/Cargo.lock"], { encoding: "utf8", maxBuffer: 1 << 26 }) : undefined;
  if (git && git.status !== 0) throw Error("locks-watch: git ls-files failed: " + git.stderr);
  const locks = git ? git.stdout.split("\0").filter(Boolean) : (readdirSync(root, { recursive: true }) as string[]).filter((path) => posix.basename(path) === "Cargo.lock");
  const known = Object.keys(state.misfits).concat(Object.keys(state.unjudged));
  return [...new Set([...locks.filter((path) => !path.startsWith(".🧬semio/")).map((path) => posix.dirname(path)), ...known])].filter((folder) => existsSync(join(root, folder, "Cargo.toml")) && existsSync(join(root, folder, "Cargo.lock"))).sort();
};

const ahead = (crates: any, tree: any, workspace: string): Gap[] => {
  const known = crates.gateCratesV1(tree), home = workspace.slice(0, Math.max(0, workspace.lastIndexOf("/"))), lock = home ? `${home}/Cargo.lock` : "Cargo.lock";
  const declared = new Map<string, { manifest: string; names: Set<string> }>(), seen = new Set<string>(), todo: string[] = [...known.members(home)];
  while (todo.length) {
    const folder = todo.pop()!, name = known.manifest(folder)?.name;
    if (seen.has(folder) || name === undefined) continue;
    seen.add(folder);
    const row = declared.get(name) ?? { manifest: folder ? `${folder}/Cargo.toml` : "Cargo.toml", names: new Set<string>() };
    for (const need of known.needs(folder)) { row.names.add(need.name); if (need.directory !== undefined) todo.push(need.directory); }
    declared.set(name, row);
  }
  const blocks = ((Bun.TOML.parse(tree.text(lock) ?? "") as any).package ?? []) as { name: string; source?: string; dependencies?: string[] }[];
  return blocks.flatMap((block) => {
    const row = block.source === undefined ? declared.get(block.name) : undefined;
    return row ? (block.dependencies ?? []).map((reference) => reference.split(" ")[0]!).filter((name) => !row.names.has(name)).map((name) => ({ manifest: row.manifest, lock, line: `extra "${name}" in the dependencies of ${block.name}` })) : [];
  });
};
const readingOf = (crates: any, tree: any, folder: string): Reading => {
  const manifest = folder === "." ? "Cargo.toml" : `${folder}/Cargo.toml`;
  try {
    Bun.TOML.parse(readFileSync(join(root, manifest), "utf8"));
    Bun.TOML.parse(readFileSync(join(root, dirname(manifest), "Cargo.lock"), "utf8"));
    return { gaps: [...crates.gateLockGapsV1(manifest, tree).map((gap: any) => ({ manifest: gap.manifest, lock: gap.lock, line: crates.gateLockLineV1(gap) })), ...ahead(crates, tree, manifest)] };
  } catch (error) {
    return { gaps: [], unread: String((error as Error).message ?? error).slice(0, 200) };
  }
};
const readAll = (crates: any, folders: readonly string[]): Map<string, Reading> => {
  const tree = crates.gateDiskTreeV1(root);
  return new Map(folders.map((folder) => [folder, readingOf(crates, tree, folder)]));
};
const keyOf = (gap: Gap): string => JSON.stringify([gap.manifest, gap.line]);

const brought = (paths: ReadonlySet<string>): Map<string, { atMs: number; machine: string }> => {
  const content = new Map([...paths].flatMap((path) => existsSync(join(root, path)) ? [[path, new Bun.CryptoHasher("sha256").update(readFileSync(join(root, path))).digest("hex")] as const] : []));
  const found = new Map<string, { atMs: number; machine: string }>(), buffer = Buffer.allocUnsafe(1 << 20);
  const take = (line: string): void => {
    if (!line.includes('Cargo.')) return;
    let event: any;
    try { event = JSON.parse(line); } catch { return; }
    if (event.operation !== "put" || !paths.has(event.path) || content.has(event.path) && event.sha256 !== content.get(event.path)) return;
    const atMs = Number(event.hlc.slice(0, 13));
    if (atMs < (found.get(event.path)?.atMs ?? Infinity)) found.set(event.path, { atMs, machine: event.hlc.split("-").slice(2).join("-") });
  };
  for (const machine of existsSync(origins) ? readdirSync(origins) : []) {
    const folder = join(origins, machine, "segments");
    for (const segment of existsSync(folder) ? readdirSync(folder).filter((name) => name.endsWith(".jsonl")) : []) {
      const file = openSync(join(folder, segment), "r"), decoder = new TextDecoder();
      let rest = "";
      for (let size = readSync(file, buffer); size > 0; size = readSync(file, buffer)) {
        const lines = (rest + decoder.decode(buffer.subarray(0, size), { stream: true })).split("\n");
        rest = lines.pop()!;
        lines.forEach(take);
      }
      closeSync(file);
    }
  }
  return found;
};

const save = (): void => { writeFileSync(stateFile + ".new", JSON.stringify(state, null, 1)); renameSync(stateFile + ".new", stateFile); };
const state: State = existsSync(stateFile) ? JSON.parse(readFileSync(stateFile, "utf8")) : { misfits: {}, unjudged: {} };

const round = async (): Promise<void> => {
  const started = performance.now(), crates = await reader(), folders = workspaces(), first = readAll(crates, folders);
  const changed = (folder: string, reading: Reading): boolean => reading.gaps.some((gap) => !state.misfits[folder]?.includes(keyOf(gap))) || (!reading.unread && !reading.gaps.length && state.misfits[folder] !== undefined);
  const doubtful = folders.filter((folder) => changed(folder, first.get(folder)!));
  if (doubtful.length) await Bun.sleep(wait * 1000);
  const second = doubtful.length ? readAll(crates, doubtful) : new Map<string, Reading>();
  const news: { folder: string; gaps: Gap[] }[] = [];
  for (const folder of folders) {
    const one = first.get(folder)!, two = second.get(folder), agreed = two ? two.gaps.filter((gap) => one.gaps.some((other) => keyOf(other) === keyOf(gap))) : [...one.gaps];
    if (two) {
      const held = state.misfits[folder] ?? [], added = agreed.filter((gap) => !held.includes(keyOf(gap)));
      if (!one.gaps.length && !two.gaps.length && !one.unread && !two.unread && state.misfits[folder]) { delete state.misfits[folder]; say({ state: "fits", machine: "", text: folder, key: [folder] }); }
      else if (added.length) { state.misfits[folder] = [...new Set([...held, ...added.map(keyOf)])]; news.push({ folder, gaps: added }); }
    }
    const why = one.unread ?? (UNJUDGED.has(folder) && !one.gaps.length && !state.misfits[folder] ? NO_INDEX : undefined);
    if (why === undefined) delete state.unjudged[folder];
    else if (state.unjudged[folder] !== why) { state.unjudged[folder] = why; say({ state: "not judged", machine: "", text: `${folder}: ${why}`, key: [folder] }); }
  }
  if (news.length) {
    const journal = brought(new Set(news.flatMap(({ folder, gaps }) => [...gaps.map((gap) => gap.manifest), gaps[0]!.lock])));
    for (const { folder, gaps } of news) {
      const gap = gaps[0]!, entry = [gap.manifest, gap.lock].flatMap((path) => journal.has(path) ? [{ path, ...journal.get(path)! }] : []).sort((left, right) => right.atMs - left.atMs)[0];
      say({ state: "misfit", machine: entry?.machine ?? "unknown", brought: entry ? `${stamp(entry.atMs).slice(0, 8)} ${entry.path}` : "no journal entry", text: `${gap.lock} ${gap.line.startsWith("extra ") ? "is ahead with" : "lacks"} ${gap.line.replace(/^extra /, "")}, ${gap.line.startsWith("extra ") ? "not declared by" : "declared by"} ${gap.manifest}${gaps.length > 1 ? ` (and ${gaps.length - 1} more lines)` : ""}`, key: [gap.lock, gap.manifest, gap.line], count: gaps.length, lines: gaps.slice(0, 20).map((other) => [other.manifest, other.line]) });
    }
  }
  save();
  const unjudged = Object.keys(state.unjudged).length, misfits = Object.keys(state.misfits).length;
  process.stdout.write(JSON.stringify({ workspaces: folders.length, misfits, unjudged, fit: folders.length - misfits - unjudged, secondReading: doubtful.length, seconds: Math.round((performance.now() - started) / 100) / 10, peakMiB: peakMiB() }) + "\n");
};

if (process.argv.includes("--once")) await round();
else {
  if (!(hours > 0)) throw Error("usage: --once or --hours=<n>");
  const end = Date.now() + hours * 3_600_000, again = process.argv.slice(1).filter((word) => !word.startsWith("--hours=")).concat("--once");
  while (Date.now() < end) {
    const next = Date.now() + every * 1000, child = Bun.spawn([process.execPath, ...again], { stdout: "ignore", stderr: "pipe" });
    const code = await child.exited;
    if (code !== 0) say({ state: "round failed", machine: "", text: (await new Response(child.stderr).text()).slice(-600), key: [String(code)] });
    await Bun.sleep(Math.max(1000, Math.min(next, end) - Date.now()));
  }
}
