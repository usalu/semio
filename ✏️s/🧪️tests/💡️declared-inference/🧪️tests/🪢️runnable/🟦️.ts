/** 🪢️ Holds every inference a plugin declares against the services its production code can run; the known differences live in the fixture. */
import { expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import fixture from "../../🧫️fixtures/🪢️runnable/🔣️.json";

const PLUGINS = join(import.meta.dir, "../../../../🔌️plugins");

type Source = { path: string; text: string };
/** 🗺️ What one plugin's names resolve to: its constants, spec bodies with the files defining them, and norm report ids. */
type Scope = { constants: Map<string, string>; specs: Map<string, { path: string; body: string }[]>; families: Map<string, string> };

/** 📜️ Every production Rust source of one plugin, without line comments. */
function sources(folder: string): Source[] {
  return readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
    if (/🧪️|🗑️|^target$|^node_modules$/.test(entry.name)) return [];
    const path = join(folder, entry.name);
    if (entry.isDirectory()) return sources(path);
    return entry.name.endsWith(".rs") ? [{ path, text: readFileSync(path, "utf8").replace(/^\s*\/\/.*$/gm, "") }] : [];
  });
}

/** 🔍️ Every match over all sources. */
const all = (files: Source[], pattern: RegExp) => files.flatMap(({ path, text }) => [...text.matchAll(pattern)].map((match) => Object.assign(match, { path })));

/** 🔭️ The names defined by `files`. */
function scopeOf(files: Source[]): Scope {
  const specs: Scope["specs"] = new Map();
  for (const match of all(files, /InferenceSpec<[^{]*?> for (\w+)[\s\S]*?fn inference_schema_id\(\)[^{]*\{\s*([^}]+?)\s*\}/g)) {
    specs.set(match[1]!, [...(specs.get(match[1]!) ?? []), { path: match.path, body: match[2]! }]);
  }
  return {
    constants: new Map(all(files, /const (\w+): &(?:'static )?str = "([^"]+)";/g).map((match) => [match[1]!, match[2]!])),
    specs,
    families: new Map(all(files, /for (\w+Family)\b[^{]*\{(?:(?!\nimpl)[\s\S])*?const REPORT_INFERENCE_ID[^=]*=\s*"([^"]+)"/g).map((match) => [match[1]!, match[2]!])),
  };
}

const plugins = readdirSync(PLUGINS, { withFileTypes: true })
  .filter((entry) => entry.isDirectory() && !entry.name.includes("🧪️"))
  .map((entry) => ({ name: entry.name, files: sources(join(PLUGINS, entry.name)) }));
const global = scopeOf(plugins.flatMap((plugin) => plugin.files));

/** 🧷️ A constant's value, the plugin's own definition first. */
const constant = (scope: Scope, expression: string) => {
  const name = expression.split("::").pop()!.trim();
  return scope.constants.get(name) ?? global.constants.get(name);
};

/** 🧬️ The id of an inference spec type; the `v<version>` of `expression` picks among equally named types, delegation is followed. */
function specId(scope: Scope, name: string, expression = "", seen: string[] = []): string | undefined {
  const candidates = scope.specs.get(name) ?? global.specs.get(name) ?? [];
  const version = expression.match(/\bv(\w+?)(?:_\d+)?::/)?.[1];
  const body = (candidates.find((candidate) => version && candidate.path.includes(`${version}/`)) ?? candidates[0])?.body;
  if (body === undefined) return undefined;
  if (body.startsWith('"')) return body.slice(1, -1);
  const delegate = body.match(/(\w+)(?:<\w+>)? as [\w:]*InferenceSpec/)?.[1];
  if (delegate && !seen.includes(delegate)) return specId(scope, delegate, expression, [...seen, name]);
  return constant(scope, body);
}

/** 🪪️ The id a source expression names: a literal, a constant or a spec type. */
function idOf(scope: Scope, expression: string): string | undefined {
  const literal = expression.match(/^"([^"]+)"/);
  if (literal) return literal[1];
  const spec = expression.match(/(\w+)(?:<\w+>)? as [\w:]*InferenceSpec/) ?? expression.match(/(\w+)::inference_schema_id/);
  if (spec) return specId(scope, spec[1]!, expression);
  return constant(scope, expression);
}

/** 📇️ The ids one plugin declares, as inference descriptors or as capability rows of kind inference. */
function declared(scope: Scope, files: Source[]): Set<string> {
  return new Set([
    ...all(files, /ArtifactInferenceDescriptor\s*\{\s*id:\s*([^\n]*?),?\s*(?:\n|inference:)/g).map((match) => idOf(scope, match[1]!) ?? match[1]!),
    ...all(files, /"inference",\s*"(s\.[^"]+)"/g).map((match) => match[1]!),
    ...all(files, /kind: "inference",\s*descriptor: "(s\.[^"]+)"/g).map((match) => match[1]!),
    ...all(files, /ArtifactCapabilityKind::inference\(\)\)\s*\.descriptor\(b"([^"]+)"\)/g).map((match) => match[1]!),
  ]);
}

/** 🏃️ The ids one plugin serves: snapshot services by their spec type, and every id reachable from a service factory that production code calls. */
function runnable(scope: Scope, files: Source[]): Set<string | undefined> {
  const served = new Set<string | undefined>([
    ...all(files, /snapshot_inference(?:_service)?::<\s*((?:[\w$]+::)*)(\w+)/g).map((match) => specId(scope, match[2]!, match[1]!)),
    ...all(files, /snapshot_inference(?:_service)?::<\s*(?:[\w$]+::)*NormReport<\s*(?:[\w$]+::)*(\w+)/g).map((match) => scope.families.get(match[1]!)),
  ]);
  const functions = new Map<string, { returns: string; body: string }[]>();
  for (const match of all(files, /^([ \t]*)(?:pub(?:\([^)]*\))? )?(?:const )?fn (\w+)[^\n{]*?\([^{]*?->\s*([^{;]+?)\s*(\{[\s\S]*?\n\1\})/gm)) {
    functions.set(match[2]!, [...(functions.get(match[2]!) ?? []), { returns: match[3]!, body: match[4]! }]);
  }
  const queue = [...functions].filter(([name, list]) => list.some((entry) => /ArtifactInferenceService\b/.test(entry.returns)) && files.some(({ text }) => new RegExp(`(?<!fn )\\b${name}\\b\\s*(?:\\(|,|\\]|\\))`).test(text))).map(([name]) => name);
  const seen = new Set<string>();
  for (let name = queue.pop(); name !== undefined; name = queue.pop()) {
    if (seen.has(name)) continue;
    seen.add(name);
    for (const { body } of functions.get(name)!) {
      for (const match of body.matchAll(/\binference_schema:\s*([^,\n}]+)/g)) served.add(idOf(scope, match[1]!.trim()));
      for (const match of body.matchAll(/\(\s*"(s\.[^"]+)"/g)) served.add(match[1]);
      for (const [word] of body.matchAll(/\b\w+\b/g)) if (functions.has(word) && !seen.has(word)) queue.push(word);
    }
  }
  return served;
}

test("every declared inference has a runnable service, save the listed differences", () => {
  const differences = plugins.flatMap((plugin) => {
    const scope = scopeOf(plugin.files);
    const served = runnable(scope, plugin.files);
    return [...declared(scope, plugin.files)].filter((id) => !served.has(id)).map((id) => `${plugin.name} ${id}`);
  });
  expect(differences.sort()).toEqual([...fixture.declaredButNotRunnable].sort());
});
