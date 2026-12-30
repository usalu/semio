#!/usr/bin/env bun
/**
 * 🚧️ The next build pause as one ordered list, see `build-pause-order-2026-12-22.md`.
 *
 * `bun build-pause.ts` rehearses: it copies only the touched files into a temporary folder, applies every file step there, undoes all of them and compares. Commands are printed, not run.
 * `bun build-pause.ts --go` applies to the live tree, stops at the first refusal and resumes a run with `--run=<folder>`.
 * `bun build-pause.ts --undo=<step|all> --run=<folder>` puts back what a step wrote.
 * `--end-state=<folder>` rehearses into `<folder>/tree` (cloned by `end-state.py`) and leaves it applied, for an audit of the result.
 * `--verify [--repair] [--run=<folder>…]` compares what the applied runs wrote with the live tree (`build-pause-verify.ts`); `--go` does it by itself and before the new freeze.
 * `--held-queue` lets `--go` run beside a queue held at limit 0. `--group=c` is the second batch and runs only by name (`c1` norms first, `c2` repo tool); `--only=<step,…>` runs single steps, a need counts when an earlier run applied it. `--group=a` is tooling only and changes no norm unit; `--group=b` makes norms rebuild and needs `a` live. Without it both, `a` first.
 * `--phase=pause|after` (default pause), `--from=<step>`, `--to=<step>`, `--skip=<step,…>`, `--slot=<file>=<path>`, `--shadow=<folder>` keeps the rehearsal copy.
 */
import { spawnSync } from "node:child_process";
import { appendFileSync, copyFileSync, cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";

const TICKET = import.meta.dir;
const LIVE = resolve(TICKET, "../../../../../../..");
const TICKET_REL = TICKET.slice(LIVE.length + 1);
const NORM = "✏️s/🔌️plugins/📕️norm";
const NDP = `${NORM}/⚖️compliance/📜️annex-and-tables/🔖️ndp`;
const EN1998 = `${NORM}/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any`;
const EN1999 = `${NORM}/🗿️artifacts/🪶️en1999`;
const NOTES = join(homedir(), "Library/Application Support/Claude/side-session-notes/local_3170ad08-0dbb-4644-8f1d-df05c65e0fbf");
const VENV = join(LIVE, ".venv/bin/python3");
const HEAVY = ["repo", "capacity", "run", "--memory=1700", "--cpu=4", "--"];
const CARGO = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=4", "--language=en", "--"];
const RUST = ["capacity-ledger", "capacity-run-admission", "capacity-decision", "capacity-run-request", "process-owned-child", "plugin-reactor-core", "plugin-testing-caller", "repo-cli", "repo-schema-twins", "repo-cargo-image-shards", "repo-cargo-lanes", "repo-cargo-broker", "repo-cli-build-request", "repo-command-build", "repo-schema-catalog"].map((name) => `semio-framework-${name}`);

import { adopt, sha, verdict, verify, type Kept } from "./build-pause-verify";

const LEDGER = join(homedir(), "build-pause", "runs.txt");

/** 📒️ The run folders that applied to live, this one last. */
function applied(run: Run): string[] {
  const listed = existsSync(LEDGER) ? readFileSync(LEDGER, "utf8").split("\n").filter(Boolean) : [];
  return [...new Set([...listed.filter((folder) => folder !== run.scratch), run.scratch])];
}

/** ⏱️ When the first of `runs` wrote its first journal. */
function began(runs: readonly string[]): number {
  return Math.min(Date.now(), ...runs.filter((run) => existsSync(join(run, "undo"))).map((run) => statSync(join(run, "undo")).birthtimeMs));
}

export type Run = { root: string; go: boolean; scratch: string; slots: Record<string, string> };
export type Step = { id: string; owner: string; title: string; phase?: "after"; group?: "a" | "b" | "c1" | "c2"; needs?: string[] } & (
  | { kind: "patch"; file: string; directory?: string; slot?: boolean; exclude?: string; tolerant?: boolean }
  | { kind: "script"; touches: (run: Run) => string[]; write: (run: Run, done: Set<string>) => Ran }
  | { kind: "command"; argv: string[][]; cwd?: string; verify?: boolean }
  | { kind: "manual"; note: string }
);
type Ran = { ok: boolean; output: string };

const sh = (argv: string[], cwd: string, env: Record<string, string> = {}): Ran => {
  const done = spawnSync(argv[0]!, argv.slice(1), { cwd, encoding: "utf8", maxBuffer: 1 << 28, env: { ...process.env, ...env } });
  return { ok: done.status === 0, output: `${done.stdout ?? ""}${done.stderr ?? ""}`.trim() || String(done.error ?? "") };
};
const tail = (ran: Ran) => ran.output.split("\n").slice(-6).join("\n    ");

function patchPath(step: Step & { kind: "patch" }, run: Run): string {
  return run.slots[step.file] ?? resolve(TICKET, step.file);
}

export function patchTouches(file: string, directory = "", exclude: string[] = []): string[] {
  const listed = sh(["git", "apply", "--numstat", "-z", ...exclude.map((path) => `--exclude=${path}`), file], tmpdir());
  if (!listed.ok) throw new Error(`unreadable patch ${file}: ${listed.output}`);
  return listed.output.split("\0").filter(Boolean).map((row) => join(directory, row.split("\t")[2]!));
}

function weld(run: Run): string {
  const folder = join(run.scratch, "en1999-weld");
  if (!existsSync(join(folder, "apply.py"))) {
    mkdirSync(folder, { recursive: true });
    const done = sh(["tar", "-xzf", join(TICKET, "en1999-weld-direction.tar.gz"), "-C", folder], run.scratch);
    if (!done.ok) throw new Error(done.output);
  }
  return folder;
}

function weldTouches(run: Run): string[] {
  return readFileSync(join(weld(run), "changed.txt"), "utf8").split("\n").filter(Boolean).map((line) => line.split("\t")[1]!);
}

function ndpOutputs(run: Run): string[] {
  const tables = sh(["/usr/bin/python3", "-I", "-B", join(run.root, NDP, "🏭️codegen/🐍️.py"), join(run.root, NDP, "🔣️.json"), join(run.root, NDP, "🗃️table.rs"), "--check"], run.root);
  return tables.output.split("\n").flatMap((line) => {
    const at = line.indexOf(NDP);
    return at < 0 ? [] : [line.slice(at).trim()];
  });
}

function ticketScript(run: Run, name: string): string {
  const path = join(run.root, TICKET_REL, name);
  if (run.root !== LIVE) {
    mkdirSync(dirname(path), { recursive: true });
    copyFileSync(join(TICKET, name), path);
  }
  return path;
}

const CLASSES = join(TICKET, "ieee754-class-constraint.patch");
const CLASS_WORDS = "🧰️framework/🔨️modules/🚪️io/🪶️sqlite-snapshot/🔢️ieee754/🧬️schema/🔣️.json";

function under(root: string, folder: string): string[] {
  if (!existsSync(join(root, folder))) return [];
  return readdirSync(join(root, folder), { withFileTypes: true }).flatMap((entry) => (entry.isDirectory() ? under(root, join(folder, entry.name)) : [join(folder, entry.name)]));
}

function snapshots(root: string): string[] {
  return readdirSync(join(root, NORM, "🗿️artifacts")).map((norm) => `${NORM}/🗿️artifacts/${norm}/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot`);
}

function classTouches(run: Run): string[] {
  return [...patchTouches(CLASSES), ...snapshots(run.root).flatMap((folder) => under(run.root, folder))];
}

function classColumns(run: Run): Ran {
  const check = sh(["git", "apply", "--check", CLASSES], run.root);
  const refused = [...new Set([...check.output.matchAll(/🗿️artifacts\/([^/\n]+)\//g)].map((found) => found[1]!))];
  if (!check.ok && !refused.length) return check;
  const applied = sh(["git", "apply", ...refused.map((norm) => `--exclude=*${norm}*`), CLASSES], run.root);
  if (!applied.ok || !refused.length) return applied;
  return sh(["/usr/bin/python3", "-I", "-B", join(TICKET, "ieee754-class-constraint.py"), "--go", run.root], run.root);
}

/** 📇️ Enters the unverified rows of a ticket row file into the NDP registry at their place by id, leaving every other byte; an id that is already held with other content, twice in the file, or neither unverified nor verified with evidence, is refused. */
export function enterRows(text: string, rows: readonly { id: string; status?: string; evidence?: string }[]): { text: string; added: number } | { refused: string } {
  const entries: { id: string }[] = JSON.parse(text).entries;
  const known = new Map(entries.map((entry) => [entry.id, JSON.stringify(entry)]));
  const fresh = new Set<string>();
  let out = text, added = 0;
  for (const row of rows) {
    if (fresh.has(row.id)) return { refused: `${row.id} twice in one file` };
    fresh.add(row.id);
    if (row.status !== "unverified" && !(row.status === "verified" && row.evidence?.trim())) return { refused: `${row.id} is neither unverified nor verified with evidence` };
    if (known.has(row.id)) {
      if (known.get(row.id) !== JSON.stringify(row)) return { refused: `${row.id} is already held with other content` };
      continue;
    }
    const after = [...known.keys()].filter((id) => id > row.id).sort()[0];
    const block = JSON.stringify(row, null, 1).split("\n").map((line) => `  ${line}`).join("\n");
    const anchor = `  {\n   "id": "${after}",\n`, end = "\n  }\n ]";
    if (out.split(after ? anchor : end).length !== 2) return { refused: `no unique place for ${row.id}` };
    out = after ? out.replace(anchor, () => `${block},\n${anchor}`) : out.replace(end, () => `\n  },\n${block}\n ]`);
    known.set(row.id, JSON.stringify(row));
    added++;
  }
  return JSON.parse(out).entries.length === entries.length + added ? { text: out, added } : { refused: "registry would not parse" };
}

/** 🔢️ Rewrites the registry in the one form the row scripts insist on: Python's spelling of numbers, one space of indent. */
const CANONICAL = 'import json,pathlib,sys; p=pathlib.Path(sys.argv[1]); p.write_text(json.dumps(json.loads(p.read_text(encoding="utf-8")),ensure_ascii=False,indent=1)+chr(10),encoding="utf-8")';

const ROW_LISTS: { file: string; list: string }[] = [];

function listedRows(file: string, list: string): { id: string; status?: string; evidence?: string }[] {
  const read = JSON.parse(readFileSync(join(TICKET, file), "utf8"));
  return Array.isArray(read) ? read : read[list];
}

const rowFile = (id: string, owner: string, file: string, list = "buildPause"): Step => {
  ROW_LISTS.push({ file, list });
  return rows(id, owner, `the registry rows of ${file}`, () => [`${NDP}/🔣️.json`], (run) => {
    const listed = listedRows(file, list);
    const other = new Map(ROW_LISTS.filter((one) => one.file !== file || one.list !== list).flatMap((one) => listedRows(one.file, one.list).map((row) => [row.id, one.file] as const)));
    const twice = listed.find((row) => other.has(row.id));
    if (twice) return { ok: false, output: `${twice.id} is in ${file} and in ${other.get(twice.id)}` };
    const registry = join(run.root, NDP, "🔣️.json");
    const entered = enterRows(readFileSync(registry, "utf8"), listed);
    if ("refused" in entered) return { ok: false, output: entered.refused };
    writeFileSync(registry, entered.text);
    const canonical = sh(["/usr/bin/python3", "-I", "-B", "-c", CANONICAL, registry], run.root);
    return canonical.ok ? { ok: true, output: `${entered.added} rows added` } : canonical;
  });
};

const rowScript = (id: string, owner: string, count: number, script: string, argv: (run: Run) => string[] = () => [], beside: string[] = []): Step =>
  rows(id, owner, `${count} registry rows`, () => [`${NDP}/🔣️.json`], (run) => {
    for (const name of beside) ticketScript(run, name);
    return sh([VENV, "-B", ticketScript(run, script), ...argv(run), "--write"], run.root);
  });

const LOCAL_AIR = "din16798-local-air-temperature.py";

/** 🌬️ The files the local-air-temperature script would write in the tree as it is, listed by the script's own dry run. */
function localAirTouches(run: Run): string[] {
  const list = `import runpy,sys\nsys.argv=[sys.argv[1],"--check",sys.argv[2]]\nheld=runpy.run_path(sys.argv[0])\nprint("\\n".join(str(path.relative_to(held["ROOT"])) for path in held["STAGED"]))`;
  const ran = sh(["/usr/bin/python3", "-I", "-B", "-c", list, join(TICKET, LOCAL_AIR), run.root], run.root);
  return ran.ok ? ran.output.split("\n").filter((line) => line.startsWith("✏️s/") || line.startsWith("🧰️framework/") || line.startsWith("🌎️hub/")) : [];
}

/** 🌬️ Runs the script and refuses a count of written files other than the count listed before, which is all an undo would restore. */
function localAirWrite(run: Run): Ran {
  const listed = localAirTouches(run).length;
  const ran = sh(["/usr/bin/python3", "-I", "-B", join(TICKET, LOCAL_AIR), "--go", run.root], run.root);
  return !ran.ok || ran.output.includes(`${listed} files written`) ? ran : { ok: false, output: `${ran.output}\nlisted ${listed} files for undo` };
}

const DIN16798 = `${NORM}/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any`;
const CRATE = "semio-s-plugin-norm-ndp";
const TABLE_CRATES: Record<string, { name: string; codes: string[] }> = {
  din4108: { name: "DIN 4108", codes: ["DIN 4108 Beiblatt 2", "DIN 4108-4", "DIN 4108-8", "DIN EN 17990"] },
  iso16757: { name: "ISO 16757", codes: ["ISO 16757-5"] },
  vdi3805: { name: "VDI 3805", codes: ["VDI 3805 Blatt 1", "VDI 3805 Blatt 2", "VDI 3805 Blatt 3", "VDI 3805 Blatt 6"] },
};
const NEW_CRATES = ["iso16757", "vdi3805"];

/** 🧶️ A `Cargo.lock` with the table crate of `key` listed and held by the registry crate, at the place cargo sorts it. */
export function lockCrate(lock: string, key: string): string {
  const name = (block: string) => /^name = "(.+)"$/m.exec(block)?.[1];
  const blocks = lock.split("[[package]]\n"), crate = `${CRATE}-${key}`;
  if (!blocks.some((block) => name(block) === CRATE) || blocks.some((block) => name(block) === crate)) return lock;
  const owner = blocks.findIndex((block) => name(block) === CRATE);
  blocks[owner] = blocks[owner]!.replace(/^dependencies = \[\n([\s\S]*?)^\]$/m, (_, held: string) => `dependencies = [\n${[...held.trimEnd().split("\n"), ` "${crate}",`].sort().join("\n")}\n]`);
  blocks.splice(blocks.findIndex((block, index) => index > 0 && (name(block) ?? "") > crate), 0, blocks.find((block) => name(block) === `${CRATE}-din4108`)!.replaceAll("din4108", key));
  return blocks.join("[[package]]\n");
}

/** 📚️ Text with the block of lines matching `line` extended by `added` and kept in order. */
function sortedLines(text: string, line: RegExp, added: string[]): string {
  const held = text.split("\n").filter((row) => line.test(row));
  const all = [...new Set([...held, ...added])].sort();
  return text.replace(held.join("\n"), () => all.join("\n"));
}

function tableFiles(root: string): string[] {
  const locks = [...OUTER_LOCKS, `${NORM}/Cargo.lock`, ...readdirSync(join(root, NORM, "🗿️artifacts")).map((artifact) => `${NORM}/🗿️artifacts/${artifact}/Cargo.lock`)];
  return [`${NDP}/🏭️codegen/🔣️.json`, `${NDP}/📦️packages/🦀️rust/Cargo.toml`, `${NORM}/Cargo.toml`, "📋️build-owners.json", ...locks.filter((path) => existsSync(join(root, path)))];
}

/** 🗂️ Declares the codes of the new rows in the codegen tables and wires the two new table crates into manifests, owners and locks; a second run changes nothing. */
export function ndpTables(run: Run): Ran {
  let changed = 0;
  const edit = (path: string, next: (text: string) => string) => {
    const before = readFileSync(join(run.root, path), "utf8"), after = next(before);
    if (after !== before) writeFileSync(join(run.root, path), after), (changed += 1);
  };
  const [codegen, manifest, workspace, owners, ...locks] = tableFiles(run.root);
  edit(codegen!, (text) => {
    const held = JSON.parse(text) as { description: string; tables: Record<string, string[]>; names: Record<string, string> };
    for (const [key, { name, codes }] of Object.entries(TABLE_CRATES)) {
      held.tables[key] = [...new Set([...(held.tables[key] ?? []), ...codes])].sort();
      held.names[key] = name;
    }
    const table = (of: object, value: (entry: any) => string) => Object.entries(of).sort(([a], [b]) => (a < b ? -1 : 1)).map(([key, entry]) => `    "${key}": ${value(entry)}`).join(",\n");
    return `{\n  "description": ${JSON.stringify(held.description)},\n  "tables": {\n${table(held.tables, (codes: string[]) => `[${codes.map((code) => JSON.stringify(code)).join(", ")}]`)}\n  },\n  "names": {\n${table(held.names, (name) => JSON.stringify(name))}\n  }\n}\n`;
  });
  edit(manifest!, (text) => sortedLines(text, new RegExp(`^${CRATE}-(?!model)`), NEW_CRATES.map((key) => `${CRATE}-${key} = { path = "../../🗃️table/${key}/📦️packages/🦀️rust" }`)));
  edit(workspace!, (text) => sortedLines(text, /^ {4}"⚖️compliance\/📜️annex-and-tables\/🔖️ndp\/🗃️table\//, NEW_CRATES.map((key) => `    "⚖️compliance/📜️annex-and-tables/🔖️ndp/🗃️table/${key}/📦️packages/🦀️rust",`)));
  edit(owners!, (text) => NEW_CRATES.reduce((held, key) => {
    if (held.includes(`"name": "${CRATE}-${key}"`)) return held;
    const from = held.lastIndexOf("    {\n", held.indexOf(`"name": "${CRATE}-din4108"`)), end = "    },\n";
    const block = held.slice(from, held.indexOf(end, from) + end.length).replaceAll("din4108", key);
    const next = [...held.matchAll(/^ {6}"name": "(.+)",$/gm)].find((found) => found.index! > from && found[1]! > `${CRATE}-${key}`)!;
    const at = held.lastIndexOf("    {\n", next.index);
    return held.slice(0, at) + block + held.slice(at);
  }, text));
  locks.forEach((path) => edit(path, (text) => NEW_CRATES.reduce(lockCrate, text)));
  return { ok: true, output: `${changed} files wired for ${NEW_CRATES.join(", ")}` };
}

const DAMAGE = "sync-damage-check.py";
/** 🕒️ Replica rows before this moment were judged with the pause of 23 December and are not asked about again. */
const DAMAGE_SINCE = new Date(2026, 11, 23, 14, 40).getTime();

export const damageMinutes = (window: number, now = Date.now()) => Math.min(window, Math.max(0, now - DAMAGE_SINCE) / 60000).toFixed(1);
const CUT = "design-case-open-refusal-patch.py";

/** ✂️ Both design-case patches, cut from the tree `from` as it is right before they are applied. */
function designCases(run: Run, from = run.root, name = "design-cases"): { folder: string; cut: Ran } {
  const folder = join(run.scratch, name);
  if (existsSync(join(folder, "design-case-open-refusal-norms.patch"))) return { folder, cut: { ok: true, output: "" } };
  mkdirSync(folder, { recursive: true });
  return { folder, cut: sh(["/usr/bin/python3", "-I", "-B", join(TICKET, CUT)], from, { X: folder, T: folder, P: NORM }) };
}

let liveCut: Ran | undefined;

/** 🪞️ What the rehearsal copy needs for the design-case cut: every file the patches cut from live would change, and the table the script counts in. */
function designCaseInputs(run: Run): string[] {
  const { folder, cut } = designCases(run, LIVE, "design-cases-live");
  liveCut = cut.ok ? undefined : { ok: false, output: `EN 1990 design-case cut (${CUT}) no longer fits live:\n${cut.output.split("\n").slice(-3).join("\n")}` };
  if (liveCut) return [];
  return [...["shared", "norms"].flatMap((part) => patchTouches(join(folder, `design-case-open-refusal-${part}.patch`))), ...under(LIVE, `${NORM}/🗿️artifacts/🔩️en1993`).filter((path) => path.endsWith("table-8-10.json"))];
}

const designCase = (id: string, file: string, more: Partial<Step> = {}): Step =>
  ({
    ...rows(id, "EN 1990", `${file}, cut right before it is applied`, (run) => (designCases(run).cut.ok ? patchTouches(join(designCases(run).folder, file)) : []), (run) => {
      if (liveCut && run.root !== LIVE) return liveCut;
      const { folder, cut } = designCases(run);
      return cut.ok ? sh(["git", "apply", join(folder, file)], run.root) : cut;
    }),
    ...more,
  }) as Step;

const patch = (id: string, owner: string, file: string, more: Partial<Step> & { directory?: string; slot?: boolean; tolerant?: boolean } = {}): Step => ({ id, owner, title: file, kind: "patch", file, ...more }) as Step;
const manual = (id: string, owner: string, note: string, more: Partial<Step> = {}): Step => ({ id, owner, title: id, kind: "manual", note, ...more }) as Step;
const command = (id: string, owner: string, title: string, argv: string[][], more: Partial<Step> & { cwd?: string } = {}): Step => ({ id, owner, title, kind: "command", argv, ...more }) as Step;
const rows = (id: string, owner: string, title: string, touches: (run: Run) => string[], write: (run: Run, done: Set<string>) => Ran): Step => ({ id, owner, title, kind: "script", touches, write });

const OUTER_LOCKS = ["✏️s/Cargo.lock", "✏️s/🔌️plugins/📕️norm/🏭️bridge/Cargo.lock", "✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock", "🌎️hub/Cargo.lock"];
const STATED = ["stated-zeros-shared.patch", "stated-zeros-din18599.patch", "stated-zeros-en1998.patch"];

/** 🔒️ `other` with each of the `added` dependencies that the `root` lock gives a package and `other` lists the package and the dependency, but not the edge. */
export function lockEdges(root: string, other: string, added: ReadonlySet<string>): string {
  const blocks = (lock: string) => lock.split("[[package]]\n");
  const name = (block: string) => /^name = "(.+)"$/m.exec(block)?.[1];
  const listed = (block: string) => [...(/^dependencies = \[\n([\s\S]*?)^\]$/m.exec(block)?.[1] ?? "").matchAll(/^ "(.+)",$/gm)].map((found) => found[1]!);
  const wanted = new Map(blocks(root).map((block) => [name(block), listed(block)]));
  const there = new Set(blocks(other).map(name));
  return blocks(other).map((block) => {
    const have = listed(block);
    const more = (wanted.get(name(block)) ?? []).filter((dependency) => added.has(dependency) && there.has(dependency) && !have.includes(dependency));
    if (!more.length || !have.length) return block;
    return block.replace(/^dependencies = \[\n[\s\S]*?^\]$/m, `dependencies = [\n${[...have, ...more].sort().map((dependency) => ` "${dependency}",`).join("\n")}\n]`);
  }).join("[[package]]\n");
}

function outerLocks(run: Run): Ran {
  const parts = STATED.flatMap((file) => readFileSync(join(TICKET, file), "utf8").split(/^diff --git |^--- /m).filter((part) => /^\+\+\+ .*Cargo\.lock$/m.test(part)));
  const added = new Set(parts.flatMap((part) => [...part.matchAll(/^\+ "(.+)",$/gm)].map((found) => found[1]!)));
  const own = parts.map((part) => readFileSync(join(run.root, /^\+\+\+ b\/(.+Cargo\.lock)$/m.exec(part)![1]!), "utf8"));
  const changed = OUTER_LOCKS.filter((path) => {
    const before = readFileSync(join(run.root, path), "utf8"), after = own.reduce((lock, source) => lockEdges(source, lock, added), before);
    if (after !== before) writeFileSync(join(run.root, path), after);
    return after !== before;
  });
  return { ok: true, output: `${changed.length} lock files refreshed for ${[...added].join(", ")}` };
}

const listed: Step[] = [
  patch("cargo-grant-callers", "coordinator", "cargo-grant-callers.patch"),
  patch("launcher-workspaces-runtime-root", "coordinator", "launcher-workspaces-runtime-root.patch"),
  patch("partition-custody", "afda2760", "compiler-partition-custody.patch"),
  patch("lane-unit-reclaim", "afda2760", "lane-unit-reclaim.patch"),
  patch("image-growth", "tooling slot", "image-growth-remedy.patch"),
  patch("content-age", "a78abc0e", "closure-content-age.patch"),
  patch("evict-host-last", "afda2760", "unit-store-evict-host-libraries-last.patch"),
  patch("first-wins", "afda2760", "fleet-first-published-wins.patch"),
  patch("slow-fleet-cheap", "afda2760", "offload-slow-fleet-keeps-cheap-units.patch"),
  patch("cas-isolation", "afda2760", "cas-test-isolation.patch"),
  patch("stage2", "tooling slot", "tooling-slot-stage2-native.patch", { exclude: "decoder-close-source-turn.patch" }),
  patch("stage2-dependency", "a78abc0e", "reinstall-log-dependency.patch", { needs: ["stage2"] }),
  patch("second-build", "afda2760", "capacity-second-build-and-lean-start.patch", { needs: ["stage2"] }),
  patch("lane-wait", "a78abc0e", "lane-wait-lends.patch"),
  patch("one-floor", "a78abc0e", "one-floor-fit-down.patch", { needs: ["lane-wait"] }),
  patch("ordering", "a78abc0e", "ordering.patch"),
  patch("live-fixes", "a78abc0e", "live-compile-fixes.patch"),
  patch("live-lock", "a78abc0e", "live-lock.patch"),
  patch("warden-private", "a78abc0e", "warden-private.patch"),
  patch("publication-collector-memory", "afda2760", "publication-collector-memory.patch"),
  patch("publication-collector-own-store", "afda2760", "publication-collector-own-store.patch", { needs: ["publication-collector-memory"] }),
  patch("font-tool-booking", "a6c7", "font-tool-booking.patch"),
  command("native-repo", "coordinator", "native build and activation of the repo binary", [["repo", "run", "repo-mcp:install"]]),
  patch("decoder-close", "tooling slot", "decoder-close-source-turn.patch"),
  patch("stack-fallback-keys", "rustB", "stack-fallback-keys.patch"),
  rowFile("rows-en1990", "EN 1990", "en1990-registry-rows-2026-12-23.json"),
  rowFile("rows-en1991", "EN 1991", "en1991-registry-rows-2026-12-23.json"),
  rowFile("rows-en1992", "EN 1992", "en1992-registry-rows-2026-12-23.json"),
  rowFile("rows-en1993", "EN 1993", "en1993-registry-rows-2026-12-23.json"),
  rowScript("rows-en1994", "EN 1994", 20, "en1994-registry-rows.py"),
  rowScript("rows-en1995", "EN 1995", 127, "en1995-registry-rows.py", (run) => [run.root], ["en1995-registry-rows-2026-12-23.json"]),
  rowScript("rows-en1996", "EN 1996", 12, "en1996-registry-rows.py", (run) => [run.root]),
  rowFile("rows-en1997", "EN 1997", "en1997-registry-rows-2026-12-23.json"),
  rowScript("rows-en1998", "EN 1998", 9, "en1998-registry-rows.py"),
  rowFile("rows-en1999", "EN 1999", "en1999-registry-rows-2026-12-23.json"),
  rowFile("rows-2-en1999", "EN 1999", "en1999-registry-rows-2-2026-12-23.json"),
  patch("m2-row-en1999", "EN 1999", "en1999-m2-row.patch"),
  rowFile("rows-din16798", "DIN EN 16798", "din16798-registry-rows-2026-12-22.json"),
  rowFile("rows-din16798-decision1", "DIN EN 16798", "din16798-registry-rows-2026-12-22.json", "decision1"),
  rowFile("rows-din16798-remaining", "DIN EN 16798", "din16798-registry-rows-2026-12-22.json", "remaining"),
  rowScript("rows-din18599", "DIN V 18599", 22, "din18599-limit-rows.py", (run) => [run.root]),
  rowFile("rows-din4108", "DIN 4108", "din4108-registry-rows-2026-12-23.json"),
  rowFile("rows-vdi3805", "VDI 3805", "vdi3805-registry-rows-2026-12-23.json"),
  rowFile("rows-iso16757", "ISO 16757", "iso16757-registry-rows-2026-12-23.json"),
  rows("ndp-tables", "coordinator", "codes of the new rows in the codegen tables; new table crates for VDI 3805 and ISO 16757", (run) => tableFiles(run.root), ndpTables),
  rows("registry-tables", "coordinator", "registry generator, then its --check", ndpOutputs, (run) => {
    const codegen = ["/usr/bin/python3", "-I", "-B", join(run.root, NDP, "🏭️codegen/🐍️.py"), join(run.root, NDP, "🔣️.json"), join(run.root, NDP, "🗃️table.rs")];
    const written = sh(codegen, run.root);
    return written.ok ? sh([...codegen, "--check"], run.root) : written;
  }),
  patch("reads-en1990", "EN 1990", "en1990-reads.patch", { needs: ["registry-tables"] }),
  patch("reads-en1992", "EN 1992", "en1992-reads.patch", { needs: ["registry-tables"] }),
  patch("reads-en1993", "EN 1993", "en1993-registry-reads.patch", { needs: ["registry-tables"] }),
  patch("reads-en1994", "EN 1994", "reads-en1994.patch", { needs: ["registry-tables"] }),
  patch("reads-en1995", "EN 1995", "en1995-reads.patch", { needs: ["registry-tables"] }),
  patch("reads-en1997", "EN 1997", "en1997-registry-reads.patch", { needs: ["registry-tables"] }),
  patch("reads-din4108", "DIN 4108", "din4108-registry-reads.patch", { needs: ["registry-tables"] }),
  patch("reads-iso16757", "ISO 16757", "iso16757-reads.patch", { needs: ["registry-tables"] }),
  patch("din18599-existing", "DIN V 18599", "din18599-existing-building.patch"),
  patch("din18599-shared", "DIN V 18599", "din18599-existing-building-shared.patch", { needs: ["din18599-existing"] }),
  rows("din16798-local-air", "DIN EN 16798", `${LOCAL_AIR} --go (all or none)`, localAirTouches, localAirWrite),
  patch("reads-din16798", "DIN EN 16798", "din16798-registry-reads.patch", { needs: ["registry-tables", "din16798-local-air"] }),
  rows("en1999-weld", "EN 1999", "weld direction: en1999-weld-direction.tar.gz, apply.py --go", weldTouches, (run) => sh(["/usr/bin/python3", "-I", "-B", join(weld(run), "apply.py"), "--go", run.root], weld(run))),
  patch("reads-en1999", "EN 1999", "en1999-reads.patch", { needs: ["en1999-weld", "registry-tables"] }),
  patch("reads-2-en1999", "EN 1999", "en1999-reads-2.patch", { needs: ["reads-en1999", "rows-2-en1999"] }),
  patch("features-en1999", "EN 1999", "features-en1999-after-weld.patch", { needs: ["reads-2-en1999"] }),
  patch("bounds-en1999", "EN 1999", "en1999-length-bounds.patch", { needs: ["en1999-weld"] }),
  patch("en1998-q", "EN 1998", "en1998-q-factor.patch", { directory: EN1998, needs: ["rows-en1998"] }),
  patch("en1998-fields", "EN 1998", "en1998-schema-fields.patch", { needs: ["en1999-weld"] }),
  patch("en1998-modal", "EN 1998", "en1998-modal.patch", { directory: EN1998, needs: ["en1998-fields"] }),
  designCase("design-cases", "design-case-open-refusal-shared.patch"),
  designCase("design-cases-norms", "design-case-open-refusal-norms.patch", { needs: ["design-cases"] }),
  patch("design-case-out-of-range", "rustB", "design-case-out-of-range.patch", { needs: ["design-cases"] }),
  patch("reads-en1991", "EN 1991", "en1991-registry-reads.patch", { needs: ["registry-tables", "design-cases-norms"] }),
  patch("area-en1991", "EN 1991", "en1991-enclosing-area.patch", { needs: ["reads-en1991", "en1998-fields"] }),
  patch("stated-zeros", "VDI 3805", "stated-zeros-shared.patch", { slot: true }),
  patch("reads-vdi3805", "VDI 3805", "vdi3805-reads.patch", { needs: ["registry-tables", "stated-zeros"] }),
  patch("stated-zeros-din18599", "DIN V 18599", "stated-zeros-din18599.patch", { needs: ["din18599-shared", "stated-zeros"] }),
  patch("din18599-limits-shared", "DIN V 18599", "din18599-limits-shared.patch", { needs: ["rows-din18599"] }),
  patch("din18599-limits", "DIN V 18599", "din18599-limits.patch", { needs: ["stated-zeros-din18599", "din18599-limits-shared"] }),
  patch("en1995-classes", "EN 1995", "en1995-tension-classes.patch", { slot: true, needs: ["rows-en1995"] }),
  patch("labels-en1991", "EN 1991", "en1991-zero-labels.patch", { slot: true }),
  patch("labels-en1997", "EN 1997", "en1997-zero-labels.patch", { slot: true }),
  patch("choice-en1997", "EN 1997", "en1997-precaution-choice.patch", { needs: ["reads-en1997", "labels-en1997"] }),
  patch("text-vdi3805", "VDI 3805", "vdi3805-oracle-text.patch", { slot: true }),
  patch("en1996-bounds-labels", "EN 1996", "en1996-mutation-bounds-and-zero-labels.patch", { needs: ["rows-en1996"] }),
  patch("iso16757-mounts", "ISO 16757", "iso16757-session-mounts.patch"),
  patch("diagrams-retire", "EN 1994", "diagrams-gallery-retire.patch"),
  patch("arena-built-pages", "shared", "arena-built-pages.patch"),
  patch("clamp-guards", "shared", "clamp-guards.patch"),
  patch("loop-bounds", "shared", "loop-bounds.patch", { needs: ["clamp-guards"] }),
  patch("arena", "rustB", "ui-arena-owner-check.patch", { slot: true }),
  patch("arena-tests", "rustB", "ui-arena-tests.patch", { needs: ["arena"], tolerant: true }),
  { ...rows("number-classes", "EN 1993", "ieee754-class-constraint.patch; refused norms are left to ieee754-class-constraint.py", classTouches, classColumns), needs: ["din18599-existing", "en1999-weld"] },
  patch("en1998-rules", "EN 1998", "en1998-rules.patch", { needs: ["en1998-modal"] }),
  patch("stated-zeros-en1998", "EN 1998", "stated-zeros-en1998.patch", { needs: ["en1998-rules", "stated-zeros"] }),
  rows("outer-locks", "DIN V 18599", "the four lock files outside the root workspace that list the crates with new stated-zero dependencies", () => OUTER_LOCKS, outerLocks),
  manual("markers", "each norm", "Design cases: tick off the inputs and append .needed() (122 to decide)", { needs: ["design-cases-norms"] }),
  patch("iso16757-check-row-dash", "shared", "iso16757-check-row-dash.patch"),
  patch("iso16757-part-infinite-ratio", "shared", "iso16757-part-infinite-ratio.patch"),
  patch("status-words", "shared", "status-words.patch"),
  command("damage-after-patches", "coordinator", "no file replaced or doubled by the replica", [["/usr/bin/python3", "-I", "-B", join(TICKET, "sync-damage-check.py")]]),
  command("schema-generate", "coordinator", "the one schema generation after all schema changes", [["repo", "schema", "generate"]]),
  command("schema-index-check", "coordinator", "the generated schema index is current", [["repo", "schema", "generate", "--check"]]),
  command("twins", "coordinator", "schema twins generate, then the norm drift check", [["repo", "schema", "twins", "generate"]]),
  command("twins-check", "coordinator", "norm twin drift", [["repo", "schema", "twins", "check", "--under", NORM]]),
  command("damage-before-freeze", "coordinator", "no file replaced or doubled by the replica", [["/usr/bin/python3", "-I", "-B", join(TICKET, "sync-damage-check.py")]]),
  command("freeze", "coordinator", "refresh ~/norm-frozen", [["/usr/bin/python3", "-I", join(TICKET, "norm-frozen-sync.py"), "freeze"]], { verify: true }),
  command("rust-tooling", "tooling owners", "Rust tests of the patched tooling crates", [[...HEAVY, ...CARGO, "test", ...RUST.flatMap((name) => ["-p", name]), "--no-fail-fast"]], { phase: "after" }),
  command("job-probes-on", "rustB", "probes for the two open receiving laws", [["git", "apply", join(TICKET, "rustB-job-probes.patch")]], { phase: "after" }),
  command("job-batch", "rustB", "job and actor batch, up to 247 packages", [["sh", join(TICKET, "run-rustB-job.sh")]], { phase: "after" }),
  command("job-probes-off", "rustB", "take the probes out again", [["git", "apply", "-R", join(TICKET, "rustB-job-probes.patch")]], { phase: "after" }),
  manual("norm-runs", "coordinator", "test-small and test-large for all 15 norms through norm-queue.sh; EN 1999 packs with REGEN_EN1999_ASSETS=1; time-budget tests in release", { phase: "after" }),
  command("hub-descriptor", "coordinator", "regenerate the hub copy of the energy extension", [["repo", "components", "describe", "norm-energy"]], { phase: "after" }),
  command("double-build", "afda2760", "proc macro double build on a quiet machine, after the release acceptance; a fix from it costs one full rebuild", [["repo", "capacity", "run", "--memory=4096", "--cpu=4", "--", "bun", join(TICKET, "proc-macro-double-build.ts")]], { phase: "after" }),
];

/** ✂️ The files a patch step leaves out: those of the patch named by `exclude`, and for a `tolerant` patch those whose hunks no longer apply. */
function left(step: Step & { kind: "patch" }, run: Run): string[] {
  const waiting = step.exclude ? patchTouches(run.slots[step.exclude] ?? resolve(TICKET, step.exclude)) : [];
  if (!step.tolerant) return waiting;
  const check = sh(["git", "-c", "core.quotePath=false", "apply", "--check", patchPath(step, run)], run.root);
  return [...waiting, ...new Set([...check.output.matchAll(/^error: patch failed: (.*):\d+$/gm)].map((found) => found[1]!))];
}

function apply(step: Step & { kind: "patch" }, run: Run, check = false, reverse = false): Ran {
  return sh(["git", "apply", ...(check ? ["--check"] : []), ...(reverse ? ["--reverse"] : []), ...left(step, run).map((path) => `--exclude=${path}`), ...(step.directory ? [`--directory=${step.directory}`] : []), patchPath(step, run)], run.root);
}

/** ✏️ `text` of the registry with the given fields of the named rows replaced, every other byte kept; an unknown row or field is refused. */
export function rewordRows(text: string, entries: readonly { id: string; replace: Record<string, string> }[]): { text: string } | { refused: string } {
  let out = text;
  for (const { id, replace } of entries) {
    const start = out.indexOf(`"id": "${id}",\n`);
    if (start < 0 || out.indexOf(`"id": "${id}",\n`, start + 1) >= 0) return { refused: `${id} is not held exactly once` };
    let row = out.slice(start, out.indexOf("\n  }", start));
    const length = row.length;
    for (const [field, value] of Object.entries(replace)) {
      const line = new RegExp(`^(\\s*${JSON.stringify(field)}: )"(?:[^"\\\\]|\\\\.)*"`, "m");
      if (!line.test(row)) return { refused: `${id} has no text field ${field}` };
      row = row.replace(line, (_, head: string) => head + JSON.stringify(value));
    }
    out = out.slice(0, start) + row + out.slice(start + length);
  }
  return { text: out };
}

/** 🗑️ `text` of the registry without the named rows, every other byte kept; an unknown row is refused. */
export function removeRows(text: string, ids: readonly string[]): { text: string } | { refused: string } {
  let out = text;
  for (const id of ids) {
    const head = `  {\n   "id": "${id}",\n`, start = out.indexOf(head);
    if (start < 0 || out.indexOf(head, start + 1) >= 0) return { refused: `${id} is not held exactly once` };
    const end = out.indexOf("\n  }", start) + "\n  }".length;
    out = out[end] === "," ? out.slice(0, start) + out.slice(end + 2) : out.slice(0, start).replace(/,\n$/, "\n") + out.slice(end + 1);
  }
  return { text: out };
}

const REGISTRY_ROWS = `${NDP}/🔣️.json`;
const COOLING = "din16798-mechanical-cooling.py";

/** 🧊️ The files the cooling script would write below `run.root`, from a run of it that writes nothing. */
function coolingTouches(run: Run): string[] {
  const code = "import runpy,sys;sys.argv=['cooling','--check',sys.argv[1]];g=runpy.run_path(__import__('os').environ['COOLING']);[print('TOUCH',p.relative_to(g['ROOT'])) for p in g['STAGED']]";
  const listed = sh(["/usr/bin/env", `COOLING=${join(TICKET, COOLING)}`, "/usr/bin/python3", "-I", "-B", "-c", code, run.root], run.root);
  if (!listed.ok) throw new Error(tail(listed));
  return listed.output.split("\n").filter((line) => line.startsWith("TOUCH ")).map((line) => line.slice(6));
}

const reworded = (id: string, file: string, needs: string[]): Step => ({ ...rows(id, "EN 1996", `${file}: replaced registry wording`, () => [REGISTRY_ROWS], (run) => {
  const path = join(run.root, REGISTRY_ROWS);
  const ran = rewordRows(readFileSync(path, "utf8"), JSON.parse(readFileSync(join(TICKET, file), "utf8")).entries);
  if ("refused" in ran) return { ok: false, output: ran.refused };
  writeFileSync(path, ran.text);
  return { ok: true, output: "registry wording replaced" };
}), needs });

const again = (id: string): Step => {
  const step = listed.find((one) => one.id === id) as Step & { kind: "command" };
  return { ...step, id: `second-${id}`, ...(step.kind === "command" && step.argv[0]!.at(-1)!.endsWith(DAMAGE) ? { argv: step.argv.map((argv) => [...argv, damageMinutes(60)]) } : {}) };
};
const UNREAD = ["ndp.en1991.1-4.cf.signboard-default", "ndp.en1995.bridge.damping-joints", "ndp.en1995.deck.default-loss", "ndp.en1997.gk1.presumptive.other"];
const after = (id: string, owner: string, ...needs: string[]) => patch(id, owner, `${id}.patch`, needs.length ? { needs } : {});

/** 🥈️ The norm part of the second batch (`after-small-runs-2026-12-23.md`), group `c1`: runs only by name, on a tree that holds both groups of the pause. */
const second: Step[] = [
  after("iso16757-detail-dash", "shared"),
  after("iso16757-rollup-dash", "shared", "iso16757-detail-dash"),
  after("iso16757-tables-scene-dash", "shared", "iso16757-rollup-dash"),
  after("iso16757-diagrams-dash", "shared", "iso16757-tables-scene-dash"),
  after("en1999-row-parts", "EN 1999"),
  rows("din16798-cooling", "DIN EN 16798", `${COOLING} --go`, coolingTouches, (run) => sh(["/usr/bin/python3", "-I", "-B", join(TICKET, COOLING), "--go", run.root], run.root)),
  after("setfield-typed-choices", "shared"),
  after("picker-every-choice", "shared", "setfield-typed-choices"),
  after("din16798-pickers", "DIN EN 16798", "din16798-cooling", "setfield-typed-choices"),
  after("en1991-pickers", "EN 1991", "setfield-typed-choices"),
  after("field-meta-choices-every-form", "shared", "din16798-pickers", "en1991-pickers"),
  after("vdi3805-kind-readonly", "VDI 3805", "setfield-typed-choices"),
  after("vdi3805-key-pickers", "VDI 3805", "picker-every-choice", "field-meta-choices-every-form", "vdi3805-kind-readonly"),
  after("tree-keys-reach-unloaded-rows", "native renderer"),
  after("tree-keys-shared-table", "browser renderer", "tree-keys-reach-unloaded-rows"),
  after("en1996-whole-counts", "EN 1996"),
  after("en1992-stud-rail-notice", "EN 1992"),
  after("en1996-inputs-and-support-sides", "EN 1996", "en1996-whole-counts"),
  after("en1990-design-case-defaults", "EN 1990"),
  after("en1991-design-case-inputs", "EN 1991", "en1991-pickers"),
  after("en1992-hidden-defaults", "EN 1992"),
  after("en1995-design-case-inputs", "EN 1995"),
  after("en1995-document-stand-ins", "EN 1995", "en1995-design-case-inputs"),
  after("en1995-document-inputs", "EN 1995", "en1995-document-stand-ins"),
  after("en1997-design-case-inputs", "EN 1997"),
  after("en1997-picker-branches", "EN 1997", "en1997-design-case-inputs"),
  after("en1991-roof-shape-tables", "EN 1991", "en1991-design-case-inputs"),
  after("en1996-situation-and-choices", "EN 1996", "en1996-inputs-and-support-sides"),
  reworded("en1996-gamma-m-wording", "en1996-gamma-m-registry-wording.json", ["en1996-situation-and-choices"]),
  after("en1996-in-plane-without-load-case", "EN 1996", "en1996-situation-and-choices"),
  after("en1996-rows-that-need-a-load", "EN 1996", "en1996-in-plane-without-load-case"),
  after("en1992-wall-end-and-choices", "EN 1992", "en1992-hidden-defaults"),
  after("din4108-offered-choices", "DIN 4108"),
  after("din4108-region-d", "DIN 4108", "din4108-offered-choices"),
  after("en1993-stand-ins", "EN 1993"),
  after("stand-ins-en1994", "EN 1994"),
  after("complete-examples-en1994", "EN 1994", "stand-ins-en1994"),
  after("golden-writes-only-on-request", "shared"),
  rows("unread-rows", "coordinator", "the registry rows no check reads any more", () => [REGISTRY_ROWS], (run) => {
    const path = join(run.root, REGISTRY_ROWS), ran = removeRows(readFileSync(path, "utf8"), UNREAD);
    if ("refused" in ran) return { ok: false, output: ran.refused };
    writeFileSync(path, ran.text);
    return { ok: true, output: `${UNREAD.length} rows removed` };
  }),
  { ...again("registry-tables"), needs: [] },
  manual("second-norm-notes", "coordinator", "print-checklist.py, once the registry is final"),
  again("damage-after-patches"),
  command("second-taxonomy", "EN 1995", "the shared mutation leaf taxonomy", [["repo", "run", "@semio-tech/norm-plugin:mutation-leaf-taxonomy-generate"]]),
  again("schema-generate"),
  command("second-dsl-index", "coordinator", "the schema document index of the DSL derive", [["repo", "run", "@semio-tech/dsl-derive-rs:generate-schema-index"]]),
  ...["schema-index-check", "twins", "twins-check", "damage-before-freeze", "freeze"].map(again),
];

/** 🧰️ The repo tool part of the second batch, group `c2`: it changes no norm and takes effect with a new `repo` binary. */
const secondTool: Step[] = [
  patch("second-batch-repo", "repo tool", "second-batch-repo-after-storage.patch"),
  after("front-door-lazy-progress", "repo tool", "second-batch-repo"),
  after("second-batch-types", "repo tool", "second-batch-repo"),
  after("adjusted-figure-race", "repo tool", "second-batch-repo"),
  after("storagekit-probe-kill", "repo tool", "second-batch-repo"),
  patch("lent-return", "repo tool", "rustB-lent-return.patch", { needs: ["second-batch-repo"] }),
  manual("second-left-out", "coordinator", "not in the second batch: queue-fields, red-fixes, replica-superseded-put-guard, the replica line merge; still open: a new repo binary"),
  { ...again("damage-after-patches"), id: "second-tool-damage" },
];

/** 📒️ The steps one of `runs` still holds a finished journal of; an undone step holds none. */
export function appliedSteps(runs: readonly string[]): Set<string> {
  return new Set(runs.flatMap((run) => (existsSync(join(run, "undo")) ? readdirSync(join(run, "undo")) : []).filter((step) => existsSync(join(run, "undo", step, "manifest.json")))));
}

/** 🅰️ Group `a` ends where the first step that changes a unit of a norm begins; what follows the pause says its group itself. */
const TOOLING_AFTER = new Set(["rust-tooling", "double-build"]);
export const STEPS: Step[] = [
  ...listed.map((step, index): Step => ({ ...step, group: (step.phase ? TOOLING_AFTER.has(step.id) : index < listed.findIndex((one) => one.id === "decoder-close")) ? "a" : "b" })),
  ...second.map((step): Step => ({ ...step, group: "c1" })),
  ...secondTool.map((step): Step => ({ ...step, group: "c2" })),
];

function files(step: Step, run: Run): string[] {
  return step.kind === "patch" ? patchTouches(patchPath(step, run), step.directory, left(step, run)) : step.kind === "script" ? step.touches(run) : [];
}

function keep(step: Step, run: Run): Kept[] {
  const folder = join(run.scratch, "undo", step.id);
  rmSync(folder, { recursive: true, force: true });
  mkdirSync(folder, { recursive: true });
  const kept = [...new Set(files(step, run))].map((path, index) => {
    const before = sha(join(run.root, path));
    if (before) copyFileSync(join(run.root, path), join(folder, String(index)));
    return { path, before, after: before };
  });
  journal(run, step, kept, true);
  return kept;
}

/** 📓️ The undo journal of one step: `open` from before its first write until it has returned. */
function journal(run: Run, step: Step, kept: Kept[], open: boolean): void {
  writeFileSync(join(run.scratch, "undo", step.id, "manifest.json"), JSON.stringify({ order: Date.now() + process.hrtime()[1] / 1e9, open, kept }, null, 1));
}

function sealed(step: Step, run: Run, kept: Kept[]): number {
  kept.forEach((file, index) => {
    file.after = sha(join(run.root, file.path));
    if (file.after && file.before !== file.after) copyFileSync(join(run.root, file.path), join(run.scratch, "undo", step.id, `${index}.after`));
  });
  journal(run, step, kept, false);
  return kept.filter((file) => file.before !== file.after).length;
}

export function undo(id: string, run: Run): Ran {
  const folder = join(run.scratch, "undo");
  const done = (existsSync(folder) ? readdirSync(folder) : []).filter((name) => existsSync(join(folder, name, "manifest.json")));
  const listed = done.map((name) => ({ name, ...JSON.parse(readFileSync(join(folder, name, "manifest.json"), "utf8")) as { order: number; open: boolean; kept: Kept[] } })).sort((a, b) => b.order - a.order);
  const wanted = listed.filter((step) => id === "all" || step.name === id);
  if (!wanted.length) return { ok: false, output: `nothing kept for ${id}` };
  for (const step of wanted) {
    const moved = step.open ? [] : step.kept.filter((file) => sha(join(run.root, file.path)) !== file.after);
    if (moved.length) return { ok: false, output: `${step.name}: changed since, not undone: ${moved.map((file) => file.path).join(", ")}` };
    step.kept.forEach((file, index) => {
      if (file.before === null) rmSync(join(run.root, file.path), { force: true });
      else if (step.open || file.before !== file.after) {
        mkdirSync(dirname(join(run.root, file.path)), { recursive: true });
        copyFileSync(join(folder, step.name, String(index)), join(run.root, file.path));
      }
    });
    rmSync(join(folder, step.name), { recursive: true, force: true });
  }
  return { ok: true, output: `undone: ${wanted.map((step) => (step.open ? `${step.name} (had not finished)` : step.name)).join(", ")}` };
}

export function perform(step: Step, run: Run, done: Set<string>): { state: string; detail: string } {
  const missing = (step.needs ?? []).filter((id) => !done.has(id));
  if (step.kind === "patch" && !existsSync(patchPath(step, run))) return step.slot ? { state: "empty slot", detail: step.file } : { state: "REFUSED", detail: `${step.file} is not in the ticket` };
  if (missing.length) return { state: "blocked", detail: `needs ${missing.join(", ")}` };
  if (step.kind === "manual") return { state: "manual", detail: step.note };
  if (step.kind === "command") {
    const shown = step.argv.map((argv) => argv.join(" ")).join(" && ");
    if (!run.go) return { state: "command", detail: shown };
    const runs = step.group?.startsWith("c") ? [run.scratch] : applied(run), since = began(runs);
    const before = step.verify ? verdict(verify(runs, run.root, since)) : { ok: true, text: "" };
    if (!before.ok) return { state: "REFUSED", detail: `${shown}\n${before.text}` };
    for (const argv of step.argv) {
      const ran = sh(argv, join(run.root, step.cwd ?? ""), { SEMIO_REMOTE_CACHE_UPLOAD: "false", SEMIO_FLEET_FETCH: "off" });
      writeFileSync(join(run.scratch, `${step.id}.log`), ran.output);
      if (!ran.ok) return { state: "REFUSED", detail: `${shown}\n    ${tail(ran)}` };
    }
    const rewritten = adopt(run.scratch, runs, run.root, step.id, since);
    return { state: "ran", detail: `${shown}${rewritten ? ` (rewrote ${rewritten} files of earlier steps)` : ""}` };
  }
  const started = Date.now();
  if (step.kind === "patch") {
    const check = apply(step, run, true);
    if (!check.ok && apply(step, run, true, true).ok) return { state: "ok", detail: "already in the tree, nothing written" };
    if (!check.ok) return { state: "REFUSED", detail: tail(check) };
  }
  const skipped = step.kind === "patch" && step.tolerant ? left(step, run) : [];
  const kept = keep(step, run);
  const ran = step.kind === "patch" ? apply(step, run) : step.write(run, done);
  const changed = sealed(step, run, kept);
  if (!ran.ok) return { state: "REFUSED", detail: `${tail(ran)}${changed ? `\n    it wrote ${changed} files: --undo=${step.id}` : ""}` };
  return { state: "ok", detail: `${changed} of ${kept.length} files changed, ${skipped.length ? `${skipped.length} files refused and left out (${skipped.join(" ")}), ` : ""}${((Date.now() - started) / 1000).toFixed(1)} s` };
}

/** ⏸️ `lines` (pid and command) without the queue scripts and everything they started; `parents` maps each pid to its parent. */
export function outsideHeldQueue(lines: readonly string[], parents: ReadonlyMap<number, number>): string[] {
  const queues = new Set(lines.filter((line) => /^\d+ sh .*norm-queue\.sh/.test(line)).map((line) => Number.parseInt(line)));
  const queued = (pid: number): boolean => queues.has(pid) || (parents.has(pid) && parents.get(pid)! > 1 && queued(parents.get(pid)!));
  return lines.filter((line) => !queued(Number.parseInt(line)));
}

/** 🚧️ Builds and queues that forbid applying; with `held`, a queue whose limit file says 0 and its own processes do not count. */
function busy(held: boolean): string[] {
  const found = sh(["pgrep", "-fl", "bin/cargo (test|build|check)|norm-queue\\.sh|norm-frozen-build\\.sh"], LIVE);
  const lines = found.output.split("\n").filter((line) => /^\d+ (sh |\S*cargo )/.test(line)).map((line) => line.slice(0, 120));
  if (!held) return lines;
  const limit = join(TICKET, "norm-queue.txt.limit");
  if (!existsSync(limit) || readFileSync(limit, "utf8").trim() !== "0") return [...lines, `--held-queue needs 0 in ${limit}`];
  return outsideHeldQueue(lines, new Map(sh(["ps", "-axo", "pid=,ppid="], LIVE).output.split("\n").map((row) => row.trim().split(/\s+/).map(Number) as [number, number])));
}

function shadow(steps: Step[], run: Run): { files: number; bytes: number } {
  const wanted = new Set<string>([`${NDP}/🏭️codegen/🐍️.py`, `${NDP}/🏭️codegen/🔣️.json`]);
  const add = (path: string) => {
    if (!existsSync(join(LIVE, path))) return;
    mkdirSync(dirname(join(run.root, path)), { recursive: true });
    cpSync(join(LIVE, path), join(run.root, path), { recursive: true, filter: (from) => !/\/(node_modules|target|__pycache__)$/.test(from) });
  };
  for (const step of steps) {
    if (step.kind === "patch" && existsSync(patchPath(step, run))) files(step, run).forEach((path) => wanted.add(path));
    if (step.id === "en1999-weld") weldTouches(run).forEach((path) => wanted.add(path));
    if (step.id === "ndp-tables") tableFiles(LIVE).forEach((path) => wanted.add(path));
    if (step.id === "din16798-local-air") localAirTouches({ ...run, root: LIVE }).forEach((path) => wanted.add(path));
    if (step.id === "din16798-local-air") wanted.add(DIN16798);
    if (step.id === "din16798-cooling") [DIN16798, ...coolingTouches({ ...run, root: LIVE })].forEach((path) => wanted.add(path));
    if (step.id === "en1996-gamma-m-wording" || step.id === "unread-rows") wanted.add(REGISTRY_ROWS);
    if (step.id === "design-cases") designCaseInputs(run).forEach((path) => wanted.add(path));
    if (step.id === "number-classes") [CLASS_WORDS, ...patchTouches(CLASSES), ...snapshots(LIVE)].forEach((path) => wanted.add(path));
  }
  [NDP, EN1999, `${NORM}/🧪️tests`, ...OUTER_LOCKS].forEach(add);
  [...wanted].forEach(add);
  let count = 0;
  let bytes = 0;
  const walk = (folder: string) => readdirSync(folder, { withFileTypes: true }).forEach((entry) => {
    const path = join(folder, entry.name);
    if (entry.isDirectory()) return walk(path);
    count += 1;
    bytes += statSync(path).size;
  });
  walk(run.root);
  return { files: count, bytes };
}

const COPY_PREFIX = "build-pause-";

function alive(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch (error) {
    return (error as NodeJS.ErrnoException).code === "EPERM";
  }
}

/** 🧹️ Removes the rehearsal copies under `folder` that no process owns any more: each names its owner in `owner`; a failed one says `failed`, and only the newest of those stays. */
export function sweepCopies(folder: string): string[] {
  const copies = readdirSync(folder, { withFileTypes: true }).filter((entry) => entry.isDirectory() && entry.name.startsWith(COPY_PREFIX)).map((entry) => join(folder, entry.name)).filter((copy) => existsSync(join(copy, "owner")) && !alive(Number(readFileSync(join(copy, "owner"), "utf8"))));
  const failed = copies.filter((copy) => existsSync(join(copy, "failed"))).sort((a, b) => statSync(join(b, "failed")).mtimeMs - statSync(join(a, "failed")).mtimeMs);
  const gone = copies.filter((copy) => copy !== failed[0]);
  gone.forEach((copy) => rmSync(copy, { recursive: true, force: true }));
  return gone;
}

/** 🏁️ The last line of a run and the only sign of success: every step was reached and none was refused or blocked. */
export function outcome(steps: readonly Step[], states: Record<string, string>, done: ReadonlySet<string>, go: boolean): { complete: boolean; line: string } {
  const short = steps.filter((step) => (states[step.id] === undefined && !done.has(step.id)) || states[step.id] === "REFUSED" || states[step.id] === "blocked").map((step) => step.id);
  return short.length ? { complete: false, line: `NOT COMPLETE: ${short.length} of ${steps.length} steps refused, blocked or not reached: ${short.join(", ")}` } : { complete: true, line: `all ${steps.length} steps ${go ? "applied" : "rehearsed"}` };
}

export function sequence(steps: Step[], run: Run, done: Set<string>, say: (line: string) => void): Record<string, string> {
  const states: Record<string, string> = {};
  for (const step of steps) {
    if (done.has(step.id)) continue;
    let result: { state: string; detail: string };
    try {
      result = perform(step, run, done);
    } catch (error) {
      result = { state: "REFUSED", detail: String(error) };
    }
    states[step.id] = result.state;
    say(`${result.state.padEnd(10)} ${step.id.padEnd(20)} ${step.owner.padEnd(14)} ${result.detail}`);
    if (result.state === "ok" || result.state === "ran" || (!run.go && result.state === "command")) done.add(step.id);
    if (run.go && result.state === "REFUSED") break;
  }
  return states;
}

/** 🎬️ One run of `plan` as the flags of `argv` say; the record of written files is that of the real plan only. */
export function main(argv: string[], plan: Step[] = STEPS): number {
  const option = (name: string) => argv.filter((arg) => arg.startsWith(`--${name}=`)).map((arg) => arg.slice(name.length + 3));
  const go = argv.includes("--go");
  const phase = option("phase")[0] ?? "pause";
  const slots = Object.fromEntries(option("slot").map((pair) => [pair.slice(0, pair.indexOf("=")), resolve(pair.slice(pair.indexOf("=") + 1))]));
  const stamp = new Date().toISOString().replace(/\D/g, "").slice(0, 14);
  const end = option("end-state")[0];
  const scratch = option("run")[0] ?? end ?? (go ? join(homedir(), "build-pause", stamp) : mkdtempSync(join(tmpdir(), COPY_PREFIX)));
  const root = go || argv.some((arg) => arg.startsWith("--undo=")) ? LIVE : (option("shadow")[0] ?? join(scratch, "tree"));
  const run: Run = { root, go: go || root === LIVE, scratch, slots };
  mkdirSync(scratch, { recursive: true });
  if (argv.includes("--verify")) {
    const runs = option("run").length ? option("run") : applied(run).filter((folder) => folder !== scratch);
    const found = verdict(verify(runs, LIVE, began(runs), argv.includes("--repair")));
    console.log(found.text);
    return found.ok ? 0 : 1;
  }
  if (option("undo")[0]) {
    const ran = undo(option("undo")[0]!, run);
    console.log(ran.output);
    return ran.ok ? 0 : 1;
  }
  const damage = plan === STEPS ? sh(["/usr/bin/python3", "-I", "-B", join(TICKET, DAMAGE), damageMinutes(240)], LIVE) : { ok: true, output: "" };
  if (!damage.ok && !go) console.log(`${damage.output.trim()}\nrehearsal goes on; --go stops here`);
  if (!damage.ok && go) return console.log(`${damage.output.trim()}\nNOT COMPLETE: the replica replaced or doubled something in live, nothing was done (${DAMAGE})`), 1;
  const group = option("group")[0];
  const all = plan.filter((step) => (step.phase ?? "pause") === phase && (group ? step.group!.startsWith(group) : !step.group!.startsWith("c")));
  const from = option("from")[0] ? all.findIndex((step) => step.id === option("from")[0]) : 0;
  const to = option("to")[0] ? all.findIndex((step) => step.id === option("to")[0]) : all.length - 1;
  if (from < 0 || to < 0) throw new Error("unknown step");
  const skip = new Set(option("skip").flatMap((list) => list.split(",")));
  const only = new Set(option("only").flatMap((list) => list.split(",")));
  const steps = all.slice(from, to + 1).filter((step) => !skip.has(step.id) && (!only.size || only.has(step.id)));
  const done = new Set<string>(existsSync(join(scratch, "done.json")) ? JSON.parse(readFileSync(join(scratch, "done.json"), "utf8")) : []);
  if (plan === STEPS && group?.startsWith("c")) appliedSteps(applied(run)).forEach((id) => steps.some((step) => step.id === id) || done.add(id));
  if (phase === "after") plan.filter((step) => !step.phase).forEach((step) => done.add(step.id));
  const building = busy(argv.includes("--held-queue"));
  console.log(`${go ? "APPLY to the live tree" : "rehearsal"}; run folder ${scratch}; ${building.length} build processes running`);
  if (go && building.length) {
    console.log(`REFUSED    precondition: a build or queue is running\n  ${building.join("\n  ")}`);
    return 1;
  }
  if (go && !option("run")[0]) {
    console.log("first a rehearsal of the same steps");
    if (main(argv.filter((arg) => arg !== "--go"), plan) !== 0) {
      console.log("REFUSED    the rehearsal does not pass; nothing was applied");
      return 1;
    }
  }
  let whole = 0;
  if (!go) {
    if (!option("run")[0] && !end) writeFileSync(join(scratch, "owner"), String(process.pid)), sweepCopies(tmpdir());
    if (end && !existsSync(root)) {
      const cloned = sh(["/usr/bin/python3", "-I", "-B", join(TICKET, "end-state.py"), end], LIVE);
      console.log(cloned.output.trim());
      if (!cloned.ok) return console.log("NOT COMPLETE: the source tree could not be cloned"), 1;
    }
    whole = end ? under(root, "").length : 0;
    mkdirSync(root, { recursive: true });
    const copied = shadow(steps, run);
    console.log(`copy: ${copied.files} files, ${(copied.bytes / 1e6).toFixed(0)} MB`);
  }
  const record = join(TICKET, `build-pause-record-${stamp}.md`);
  if (go) writeFileSync(record, `# Build pause run ${stamp}\n\nRun folder \`${scratch}\`.\n\n\`\`\`\n`);
  if (go && plan === STEPS) mkdirSync(dirname(LEDGER), { recursive: true }), appendFileSync(LEDGER, `${scratch}\n`);
  const started = Date.now();
  const states = sequence(steps, { ...run, go }, done, (line) => {
    console.log(line);
    if (go) appendFileSync(record, `${new Date().toTimeString().slice(0, 8)} ${line}\n`);
    if (go) writeFileSync(join(scratch, "done.json"), JSON.stringify([...done]));
  });
  const compared = verdict(verify(go && plan === STEPS && !group?.startsWith("c") ? applied(run) : [scratch], root, started));
  console.log(compared.text);
  if (go) appendFileSync(record, `${compared.text}\n\`\`\`\n`);
  const refused = Object.entries(states).filter(([, state]) => state === "REFUSED" || state === "blocked").map(([id]) => id);
  console.log(`file steps took ${((Date.now() - started) / 1000).toFixed(1)} s; refused or blocked: ${refused.join(", ") || "none"}`);
  if (!go) {
    const wrote = Object.fromEntries((existsSync(join(scratch, "undo")) ? readdirSync(join(scratch, "undo")) : []).filter((id) => existsSync(join(scratch, "undo", id, "manifest.json"))).map((id) => [id, (JSON.parse(readFileSync(join(scratch, "undo", id, "manifest.json"), "utf8")).kept as Kept[]).map((file) => file.path)]));
    if (plan === STEPS) {
      mkdirSync(join(TICKET, "🗑️generated"), { recursive: true });
      writeFileSync(join(TICKET, "🗑️generated", "build-pause-written.json"), JSON.stringify(wrote, null, 1));
    }
    const written = Object.values(wrote).flat();
    if (end) {
      const left = under(root, "").length;
      if (left < whole * 0.99) return console.log(`NOT COMPLETE: ${left} of ${whole} files are left in ${root}, something deleted from the tree while the steps ran`), 1;
      console.log(`end state kept in ${root}, ${left} files of ${whole} cloned`);
    }
    else {
      const back = written.length ? undo("all", run) : { ok: true, output: "nothing to undo" };
      const differing = [...new Set(written)].filter((path) => sha(join(root, path)) !== sha(join(LIVE, path)));
      console.log(`undo of all steps: ${back.ok ? `${differing.length} files differ from live` : back.output}`);
      const clean = back.ok && !differing.length && !refused.length;
      if (!option("run")[0] && !option("shadow")[0]) {
        if (clean) rmSync(scratch, { recursive: true, force: true });
        else writeFileSync(join(scratch, "failed"), ""), console.log(`failed rehearsal kept in ${scratch} until the next one fails`);
      }
      if (!back.ok || differing.length) return 1;
    }
  }
  const ended = outcome(steps, states, done, go);
  console.log(compared.ok ? ended.line : `NOT COMPLETE: files differ from what the steps wrote (--verify, then --verify --repair); ${ended.line}`);
  if (go) appendFileSync(record, `${ended.line}\n`);
  return ended.complete && compared.ok ? 0 : 1;
}

if (import.meta.main) {
  const argv = process.argv.slice(2);
  if (argv.some((arg) => arg.startsWith("--undo=") || arg === "--verify") || process.env.SEMIO_HOST_CAPACITY_GRANT) process.exit(main(argv));
  const booked = spawnSync("repo", ["--language=en", "capacity", "run", `--memory=${argv.includes("--go") ? 1700 : 900}`, "--", process.execPath, import.meta.filename, ...argv], { cwd: LIVE, stdio: "inherit" });
  if (booked.signal) console.log(`NOT COMPLETE: the run was ended by ${booked.signal}`);
  process.exit(booked.status ?? 1);
}
