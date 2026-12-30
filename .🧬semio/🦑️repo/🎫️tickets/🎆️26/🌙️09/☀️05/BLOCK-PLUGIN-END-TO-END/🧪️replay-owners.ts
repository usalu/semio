/** 🔁️ Every document-store catalog a surface builds can replay its history, so a document kept for undo reloads. */
import { expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import law from "./🔣️replay-owners.json";

const workspace = resolve(import.meta.dir, "../../../../../../..");

function sources(directory: string): string[] {
  return readdirSync(directory, { withFileTypes: true }).flatMap(entry => {
    if (entry.name.startsWith(".") || entry.name === "target" || entry.name === "node_modules" || entry.name.includes("🧪️")) return [];
    const path = join(directory, entry.name);
    return entry.isDirectory() ? sources(path) : entry.name.endsWith(".rs") ? [path] : [];
  });
}

const files = new Map(law.roots.flatMap(root => sources(join(workspace, root))).map(path => [path, readFileSync(path, "utf8")]));

/** 🧱️ The brace-balanced body of the item whose head starts at `from`. */
function body(text: string, from: number): string {
  const open = text.indexOf("{", from);
  let depth = 0;
  for (let index = open; index < text.length; index++) {
    if (text[index] === "{") depth++;
    else if (text[index] === "}" && --depth === 0) return text.slice(open, index + 1);
  }
  return text.slice(open);
}

/** 🔎️ Whether a catalog builder names a replay authority itself or through the functions it calls. */
function replays(path: string, code: string, seen: Set<string>): boolean {
  if (law.replayAuthorities.some(authority => code.includes(authority)) || law.forwarders.some(forwarder => code.includes(forwarder))) return true;
  if (law.editless.some(editless => path === join(workspace, editless))) return true;
  return [...code.matchAll(/([A-Za-z_]\w*)\s*(?:::<[^>]*>)?\(\s*grant\b/gu)].some(([, name]) => name !== "Some" && definitions(name!).some(([file, found]) => !seen.has(found) && replays(file, found, new Set([...seen, found]))));
}

function definitions(name: string): [string, string][] {
  const head = new RegExp(`\\bfn ${name}\\b`, "gu");
  return [...files].flatMap(([path, text]) => [...text.matchAll(head)].map((match): [string, string] => [path, body(text, match.index)]));
}

test("every surface's document-store catalog replays history", () => {
  const overrides = definitions("build_document_store_owners").filter(([, code]) => !code.includes("$document_store_owners(grant)"));
  const named = [...files].flatMap(([path, text]) => [...text.matchAll(/\bdocument_store_owners:\s*(?:\w+::)*(\w+)\s*,/gu)].flatMap(match => definitions(match[1]!)));
  expect(overrides.length).toBeGreaterThan(20);
  expect([...overrides, ...named].filter(([path, code]) => !replays(path, code, new Set([code]))).map(([path]) => path.slice(workspace.length + 1))).toEqual([]);
}, 60_000);

test("the three surface traits replay by default and demand mutations that cross the replay", () => {
  for (const path of law.traitDefaults) {
    const text = files.get(join(workspace, path))!;
    expect(body(text, text.indexOf("fn build_document_store_owners"))).toContain("cold_replay_document_store_owners");
    expect(body(text, text.indexOf("fn document_store_owners_source_demands"))).toContain("cold_replay_document_store_owners_source_demands");
    expect(text).toMatch(/type Mutation: .*StoreMutationFor<Self::Snapshot>.* \+ Sync \+ /u);
  }
});
