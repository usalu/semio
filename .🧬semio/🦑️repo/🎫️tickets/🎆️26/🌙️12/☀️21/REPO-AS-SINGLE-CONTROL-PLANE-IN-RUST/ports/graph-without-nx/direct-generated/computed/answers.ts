/** 🔏️ The sealer's answer per script target: whether everything its script can load is free of generator outputs, with the files that answer was read from. The direct route reads it and takes the sealed route without a current one.
 * @see ../../../🗂️queries/direct_answer.rs */
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, readdirSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, posix } from "node:path";
import { repository, taxonomyPath, walker, type Output, type Reach } from "../🟦️";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };

export type Answer = Readonly<{ version: 1; task: string; argv: readonly string[]; cwd: string; free: boolean; outputs: string; files: readonly (readonly [string, number, string, string])[]; absent: readonly string[] }>;
export type Script = Readonly<{ task: string; argv: readonly string[]; cwd: string }>;

const policy = schema.$defs.Policy.const;
const sha256 = (data: string | Uint8Array) => createHash("sha256").update(data).digest("hex");
const stamp = (path: string) => { const row = statSync(path, { bigint: true }); return [Number(row.size), row.mtimeNs.toString()] as const; };

/** 📍️ The answer file of one task. */
export const answerPath = (root: string, task: string): string => join(root, policy.directory, `${sha256(task)}.json`);

/** 📜️ The script a target runs, when its declared command names one literally. */
export function scriptOf(task: string, directory: string, target: any): Script | undefined {
  const options = target?.options ?? {};
  if ((target?.executor && target.executor !== "repo:script") || options.program) return undefined;
  const words: string[] = String(options.command ?? target?.command ?? "").split(" ");
  if (words.shift() !== "repo" || !words[0]?.startsWith("./") || !/\.(ts|mjs|js)$/.test(words[0])) return undefined;
  const cwd = posix.normalize(String(options.cwd ?? directory).replace("{projectRoot}", directory).replace("{workspaceRoot}", "."));
  return { task, argv: [...words, ...(options.forwardAllArgs === false ? [] : (options.args ?? []))], cwd };
}

/** 🧾️ The answer for one script from what it can load. */
export function answerFor(root: string, script: Script, reach: (entries: readonly string[], words: readonly string[]) => Reach, outputs: readonly Output[]): Answer {
  const entry = posix.join(script.cwd, script.argv[0]!);
  const reached = reach([entry], script.argv.slice(1));
  const files = [...new Set([...reached.files, taxonomyPath])].filter((path) => existsSync(join(root, path))).sort().map((path) => [path, ...stamp(join(root, path)), sha256(readFileSync(join(root, path)))] as const);
  return { version: 1, ...script, free: existsSync(join(root, entry)) && !reached.generated.size && !reached.undeclared.size, outputs: sha256(JSON.stringify(outputs)), files, absent: [...reached.absent].sort() };
}

function current(root: string, script: Script, outputs: string): boolean {
  try {
    const held: Answer = JSON.parse(readFileSync(answerPath(root, script.task), "utf8"));
    return held.version === 1 && held.outputs === outputs && held.cwd === script.cwd && held.argv.join("\0") === script.argv.join("\0")
      && held.files.every(([path, size, mtime]) => { const [length, at] = stamp(join(root, path)); return length === size && at === mtime; })
      && held.absent.every((path) => !existsSync(join(root, path)));
  } catch { return false; }
}

/** 🏭️ Brings the answers of a checkout up to date: only the ones whose files moved are computed again, answers without a script go, and the caller can cancel between two tasks. */
export async function sealDirectAnswersV1(root: string, port: Readonly<{ signal?: AbortSignal; progress?: (done: number, total: number) => void }> = {}): Promise<Readonly<{ written: number; kept: number; removed: number }>> {
  const { listed, outputs } = repository(root), outputsDigest = sha256(JSON.stringify(outputs));
  const scripts = listed.filter((path) => path.endsWith("📋️project.json")).flatMap((path) => {
    const document = JSON.parse(readFileSync(join(root, path), "utf8"));
    return Object.entries<any>(document.name ? (document.targets ?? {}) : {}).flatMap(([key, target]) => scriptOf(`${document.name}:${key}`, dirname(path), target) ?? []);
  });
  const reach = walker(root, listed, outputs), directory = join(root, policy.directory);
  mkdirSync(directory, { recursive: true });
  let written = 0, kept = 0, removed = 0;
  for (const [index, script] of scripts.entries()) {
    port.signal?.throwIfAborted();
    if (current(root, script, outputsDigest)) kept++;
    else {
      const file = answerPath(root, script.task), temporary = `${file}.${process.pid}`;
      writeFileSync(temporary, JSON.stringify(answerFor(root, script, reach, outputs)));
      renameSync(temporary, file);
      written++;
      await new Promise((done) => setImmediate(done));
    }
    port.progress?.(index + 1, scripts.length);
  }
  const wanted = new Set(scripts.map((script) => `${sha256(script.task)}.json`));
  for (const name of readdirSync(directory)) if (name.endsWith(".json") && !wanted.has(name)) { rmSync(join(directory, name), { force: true }); removed++; }
  return { written, kept, removed };
}

if (import.meta.main) {
  const [root, language] = process.argv.slice(2) as [string, "en" | "de"];
  const messages = schema.$defs.Messages.const[language];
  const say = (key: "sealing" | "sealed", values: Record<string, number>) => process.stderr.write(`${Object.entries(values).reduce((text, [name, value]) => text.replace(`{${name}}`, String(value)), messages[key])}\n`);
  const cancel = new AbortController();
  for (const name of ["SIGINT", "SIGTERM"] as const) process.once(name, () => cancel.abort());
  say("sealed", await sealDirectAnswersV1(root, { signal: cancel.signal, progress: (done, total) => { if (done % 100 === 0 || done === total) say("sealing", { done, total }); } }));
}
