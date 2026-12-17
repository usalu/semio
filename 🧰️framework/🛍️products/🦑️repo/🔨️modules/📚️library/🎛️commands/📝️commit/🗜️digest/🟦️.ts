/** 🗜️ The bounded digest of a staged index: one tally, a weighted folder tree and the excerpt picks, whose size depends on the row and excerpt budgets and never on the diff. Mirrors `🦀️.rs`; paths compare by code point like Rust and Python. */

const TICKETS_DIR = "🎫️tickets/";
const SCHEMA_DIR = "🧬️schema/";
const GENERATED_DIR = "🗑️generated/";
const GUIDE_FILES = ["SKILL.md", "AGENTS.md", "README.md", "CLAUDE.md"];
const LOCK_SUFFIXES = [".lock", ".lockb", "lock.json", "lock.yaml"];

/** ✂️ Above this many changed lines a file is a dump, not an excerpt. */
export const EXCERPT_CHURN_LIMIT = 400;

/** 🧾️ One staged path: its status letter, its line counters and whether git saw binary content. */
export type DigestChange = { status: string; path: string; added: number; removed: number; binary: boolean };

/** 📊️ Counters of a set of changes. */
export type DigestTally = { files: number; added: number; removed: number; created: number; modified: number; deleted: number };

/** 🌳️ One digest row: a file, or a folder that stays closed, with the tally beneath it. */
export type DigestRow = { path: string; folder: boolean; tally: DigestTally };

type Node = { tally: DigestTally; children: Map<string, Node> };

const emptyTally = (): DigestTally => ({ files: 0, added: 0, removed: 0, created: 0, modified: 0, deleted: 0 });

function count(tally: DigestTally, change: DigestChange): void {
  tally.files++;
  tally.added += change.added;
  tally.removed += change.removed;
  if (change.status === "A") tally.created++;
  else if (change.status === "D") tally.deleted++;
  else tally.modified++;
}

const weight = (tally: DigestTally): number => tally.files + tally.added + tally.removed;

/** 🔤️ Code point order, the order of UTF-8 bytes. */
export function compareCodePoints(a: string, b: string): number {
  const x = [...a], y = [...b];
  for (let index = 0; index < Math.min(x.length, y.length); index++) {
    const delta = x[index]!.codePointAt(0)! - y[index]!.codePointAt(0)!;
    if (delta !== 0) return delta;
  }
  return x.length - y.length;
}

/** ➕️ The tally of all changes. */
export function digestTally(changes: DigestChange[]): DigestTally {
  const tally = emptyTally();
  for (const change of changes) count(tally, change);
  return tally;
}

const sortedChildren = (node: Node): [string, Node][] => [...node.children].sort(([a], [b]) => compareCodePoints(a, b));

/** 🌳️ Opens the heaviest folders first while the rows fit the limit; ties open the smaller path first, rows come sorted by path. */
export function digestTreeRows(changes: DigestChange[], limit: number): DigestRow[] {
  const root: Node = { tally: emptyTally(), children: new Map() };
  for (const change of changes) {
    let node = root;
    for (const segment of change.path.split("/")) {
      let child = node.children.get(segment);
      if (!child) node.children.set(segment, (child = { tally: emptyTally(), children: new Map() }));
      node = child;
      count(node.tally, change);
    }
  }
  const open: [string, Node][] = sortedChildren(root);
  for (;;) {
    const folders = open.map((_, index) => index).filter((index) => open[index]![1].children.size > 0);
    folders.sort((a, b) => weight(open[b]![1].tally) - weight(open[a]![1].tally) || compareCodePoints(open[a]![0], open[b]![0]));
    const index = folders.find((index) => open.length - 1 + open[index]![1].children.size <= limit);
    if (index === undefined) break;
    const [path, node] = open.splice(index, 1)[0]!;
    open.push(...sortedChildren(node).map(([name, child]): [string, Node] => [path + "/" + name, child]));
  }
  open.sort(([a], [b]) => compareCodePoints(a, b));
  return open.map(([path, node]) => ({ path, folder: node.children.size > 0, tally: node.tally }));
}

/** 🖌️ Renders a tally as `×files +added -removed` with the nonzero `A`, `M` and `D` counts. */
export function renderDigestTally(tally: DigestTally): string {
  let text = `×${tally.files} +${tally.added} -${tally.removed}`;
  for (const [letter, n] of [["A", tally.created], ["M", tally.modified], ["D", tally.deleted]] as const) if (n > 0) text += ` ${letter}${n}`;
  return text;
}

/** 🖌️ Renders a row as its path, a trailing `/` for a folder, and its tally. */
export function renderDigestRow(row: DigestRow): string {
  return `${row.path}${row.folder ? "/" : ""}  ${renderDigestTally(row.tally)}`;
}

const basename = (path: string): string => path.slice(path.lastIndexOf("/") + 1);
const parent = (path: string): string => (path.includes("/") ? path.slice(0, path.lastIndexOf("/")) : "");

/** 🏅️ The excerpt class of a change: plans, ticket notes, guides, schemas, then focused edits; none for deletions, binaries, lockfiles, generated output and dumps. */
export function excerptClass(change: DigestChange): number | null {
  const churn = change.added + change.removed, path = change.path;
  if (change.status === "D" || change.binary || churn === 0 || path.includes(GENERATED_DIR) || LOCK_SUFFIXES.some((suffix) => path.endsWith(suffix))) return null;
  if (path.includes(TICKETS_DIR) && path.endsWith(".plan.md")) return 0;
  if (path.includes(TICKETS_DIR) && path.endsWith(".md")) return 1;
  if (GUIDE_FILES.includes(basename(path)) || path.endsWith(".feature")) return 2;
  if (path.includes(SCHEMA_DIR)) return 3;
  return churn <= EXCERPT_CHURN_LIMIT ? 4 : null;
}

const group = (path: string, kind: number): string => (kind <= 2 ? parent(path) : parent(path).split("/").slice(0, 4).join("/"));

/** 🎯️ The paths worth an excerpt, at most `max`: by class, then most changed lines, then path; one per class and folder group so the picks spread over the tree. */
export function excerptPicks(changes: DigestChange[], max: number): string[] {
  const ranked = changes.flatMap((change) => {
    const kind = excerptClass(change);
    return kind === null ? [] : [{ kind, change }];
  });
  ranked.sort((a, b) => a.kind - b.kind || b.change.added + b.change.removed - (a.change.added + a.change.removed) || compareCodePoints(a.change.path, b.change.path));
  const seen = new Set<string>(), picks: string[] = [];
  for (const { kind, change } of ranked) {
    if (picks.length >= max) break;
    const key = kind + "\u0000" + group(change.path, kind);
    if (seen.has(key)) continue;
    seen.add(key);
    picks.push(change.path);
  }
  return picks;
}

/** ✂️ Cuts a patch to at most `bytes` UTF-8 bytes at a line end and answers the kept text and how many lines were dropped. */
export function clipPatch(patch: string, bytes: number): [string, number] {
  const encoded = Buffer.from(patch, "utf8");
  if (encoded.length <= bytes) return [patch, 0];
  let end = bytes;
  while (end > 0 && (encoded[end]! & 0xc0) === 0x80) end--;
  const cut = encoded.subarray(0, end).lastIndexOf(0x0a) + 1;
  const rest = encoded.subarray(cut).toString("utf8");
  return [encoded.subarray(0, cut).toString("utf8"), rest === "" ? 0 : rest.split("\n").length - (rest.endsWith("\n") ? 1 : 0)];
}

/** 🧩️ Parses `git diff --raw --numstat -z --no-renames`: raw records give the status, numstat records the counters. */
export function parseRawNumstat(raw: string): DigestChange[] {
  const fields = raw.split("\u0000"), status = new Map<string, string>(), changes: DigestChange[] = [];
  for (let index = 0; index < fields.length; index++) {
    const field = fields[index]!;
    if (field === "") continue;
    if (field.startsWith(":")) {
      const path = fields[++index];
      if (path !== undefined) status.set(path, field.slice(field.lastIndexOf(" ") + 1).charAt(0) || "M");
      continue;
    }
    const parts = field.split("\t");
    if (parts.length < 3) continue;
    const [added, removed] = parts as [string, string], path = parts.slice(2).join("\t");
    changes.push({ status: status.get(path) ?? "M", path, added: Number.parseInt(added, 10) || 0, removed: Number.parseInt(removed, 10) || 0, binary: added === "-" && removed === "-" });
  }
  return changes;
}
