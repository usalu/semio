/** 🔎️ Finds four causes of a red first large run without a build: unlabelled mutation inputs, sibling nodes that share the fallback key, tests that render without an arena owner, and tests that read the always empty mutation list of a dispatch.
 * Usage, from the repository root: `bun <ticket>/norm-pre-large-audit.ts [norm …]`; without a norm it reads every norm. Exit code 1 when a label is missing. */
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { join, relative } from "node:path";
import { pathToFileURL } from "node:url";

const root = process.cwd();
const norms = join(root, "✏️s/🔌️plugins/📕️norm/🗿️artifacts");
const { mutationInputAudit } = await import(pathToFileURL(join(root, "🧰️framework/🔨️modules/🛂️manifest/🟦️.ts")).href);

/** 📂️ Every file below `path`, build output left out. */
const files = (path: string): string[] => readdirSync(path, { withFileTypes: true }).flatMap((entry) => (entry.isDirectory() ? (["target", "node_modules", "🗑️generated"].includes(entry.name) ? [] : files(join(path, entry.name))) : [join(path, entry.name)]));

const documents = new Map<string, object>();
for (const directory of ["🧰️framework/🔨️modules", "✏️s/🔌️plugins/📕️norm"]) {
  for (const path of files(join(root, directory)).filter((path) => path.endsWith("🔣️.json") && path.includes("🧬️schema"))) {
    const schema = JSON.parse(readFileSync(path, "utf8"));
    if (typeof schema.$id === "string") documents.set(schema.$id, schema);
  }
}

/** 📏️ The balanced argument text that starts at the bracket at `start`. */
const balanced = (text: string, start: number): string => {
  let depth = 0;
  for (let index = start; index < text.length; index += 1) {
    if ("([{".includes(text[index]!)) depth += 1;
    if (")]}".includes(text[index]!) && --depth === 0) return text.slice(start, index + 1);
  }
  return text.slice(start);
};

const wanted = process.argv.slice(2);
let missing = 0;
for (const norm of readdirSync(norms).filter((name) => existsSync(join(norms, name, "🏅️standards")) && (wanted.length === 0 || wanted.some((want) => name.endsWith(want))))) {
  const paths = files(join(norms, norm));
  const labels = paths.filter((path) => /🧬️mutations\/[^/]+\/🧬️schema\/🔣️\.json$/u.test(path)).flatMap((path) => {
    const leaf = path.split("/").at(-3)!;
    return mutationInputAudit(JSON.parse(readFileSync(path, "utf8")), (id: string) => documents.get(id)).findings.map((finding: Error & { code: string; pointer: string }) => `${leaf} ${finding.pointer} ${finding.code}: ${finding.message}`);
  });
  const rust = paths.filter((path) => path.endsWith(".rs")).map((path) => [relative(join(norms, norm), path), readFileSync(path, "utf8")] as const);
  const stacks = rust.filter(([path]) => !path.includes("🧪️tests")).flatMap(([path, text]) => [...text.matchAll(/\bstack\((?=vec!|children|panels)/gu)].map(({ index, 0: name }) => `${path}:${text.slice(0, index).split("\n").length} ${balanced(text, index + name.length - 1).replaceAll(/\s+/gu, " ").slice(0, 160)}`));
  const functions = rust.filter(([path]) => path.includes("🧪️tests")).flatMap(([path, text]) =>
    [...text.matchAll(/((?:^\s*#\[[^\n]*\]\s*\n)*)\s*(?:pub(?:\([^)]*\))? )?(?:async )?fn (\w+)/gmu)].map((match) => ({ path, name: match[2]!, test: /test\]/u.test(match[1]!), body: balanced(text, text.indexOf("{", match.index + match[0].length)) })),
  );
  const helpers = Map.groupBy(functions.filter(({ test }) => !test), ({ name }) => name);
  const reaches = (body: string, pattern: RegExp, seen = new Set<string>()): boolean =>
    pattern.test(body) || [...body.matchAll(/\b(\w+)\(/gu)].some(({ 1: name }) => !seen.has(name!) && helpers.has(name!) && (seen.add(name!), helpers.get(name!)!.some((helper) => reaches(helper.body, pattern, seen))));
  const unowned = functions.filter(({ test, body }) => test && !body.includes("Unknown body") && reaches(body, /project_and_retire_fixture_tree/u) && !reaches(body, /FixtureUiArena|UiArenaFixture|law_ui_arena|OriginalFixtureScope|app_with_registry|new_app/u)).map(({ path, name }) => `${path} ${name}`);
  const receipts = functions.filter(({ test }) => test).flatMap(({ path, name, body }) => [...body.matchAll(/(!?)(?:result|saved|cleared|edited)\.mutations\.(?:is_empty\(\)|len\(\))/gu)].map((match) => `${path} ${name}: ${match[0]}`));
  missing += labels.length;
  console.log(`\n## ${norm}: ${labels.length} label findings, ${stacks.length} stacks to read, ${unowned.length} tests without an owner, ${receipts.length} reads of the empty mutation list`);
  for (const [title, rows] of [["label", labels], ["stack", stacks], ["arena", unowned], ["receipt", receipts]] as const) for (const row of rows) console.log(`${title}  ${row}`);
}
process.exitCode = missing === 0 ? 0 : 1;
