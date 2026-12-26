/** ⚖️ No agent-visible action may require a payload field its manifest does not declare. Read statically from the editor
 * descriptors and the handler sources; every exception stands with its reason in the fixture. */
import { expect, test } from "bun:test";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };

function root(): string {
  let folder = import.meta.dir;
  while (!existsSync(join(folder, "🌎️hub/🧩️compositions"))) folder = dirname(folder);
  return folder;
}

type Row = { path: string; attributes: string; body: string };
const camel = (name: string) => name.split("_").map((part, index) => (index ? part.charAt(0).toUpperCase() + part.slice(1) : part)).join("");
const push = <T>(map: Map<string, T[]>, key: string, value: T) => void (map.get(key) ?? map.set(key, []).get(key)!).push(value);

function violations(): string[] {
  const base = root();
  const plugins = join(base, "✏️s/🔌️plugins");
  const structs = new Map<string, Row[]>();
  const routes = new Map<string, { path: string; struct: string }[]>();
  const declarations = new Map<string, { path: string; block: string }[]>();
  const owners = new Set<string>();
  for (const entry of readdirSync(plugins, { recursive: true }) as string[]) {
    if (!entry.endsWith(".rs") || entry.includes("🧪️") || entry.includes("🧫️")) continue;
    const owner = entry.split("/")[0]!;
    const body = readFileSync(join(plugins, entry), "utf8");
    owners.add(owner);
    for (const m of body.matchAll(/((?:#\[[^\n]*\]\n)*)pub struct (\w+)\s*\{([^}]*)\}/g)) push(structs, `${owner} ${m[2]}`, { path: entry, attributes: m[1]!, body: m[3]! });
    for (const m of body.matchAll(/"(\w+)"\s+as\s+"[\w-]+"\s*=>\s*(?:\w+::)?(\w+)/g)) push(routes, `${owner} ${m[1]}`, { path: entry, struct: m[2]! });
    for (const arm of body.matchAll(/((?:"\w+"\s*\|\s*)*"\w+")\s*=>\s*(vec!\[[^\n]*)/g)) for (const action of arm[1]!.match(/\w+/g)!) push(declarations, `${owner} ${action}`, { path: entry, block: arm[2]! });
    for (const start of body.matchAll(/\.(?:action|command)_args\(\s*"(\w+)"/g)) {
      let depth = 1;
      let at = body.indexOf("(", start.index) + 1;
      while (depth && at < body.length) depth += body[at] === "(" ? 1 : body[at] === ")" ? -1 : 0, at++;
      push(declarations, `${owner} ${start[1]}`, { path: entry, block: body.slice(start.index + start[0].length, at) });
    }
  }
  const declared = (owner: string, kind: string, action: string) => {
    const ids = new Set<string>();
    for (const { path, block } of declarations.get(`${owner} ${action}`) ?? []) {
      const artifact = path.split("/")[2]?.split("\uFE0F").pop() ?? "";
      if (!path.includes(kind) && !kind.endsWith(artifact)) continue;
      for (const m of block.matchAll(/ActionArgDef::shared\(\s*"([\w.]+)"/g)) ids.add(m[1]!.split(".")[0]!);
      for (const m of block.matchAll(/ActionArgDef::(?!shared)\w+\(\s*"(\w+)"/g)) ids.add(m[1]!);
    }
    return ids;
  };
  const required = ({ attributes, body }: Row) => {
    const fields: string[] = [];
    let pending: string[] = [];
    for (const line of body.split("\n").map((text) => text.trim())) {
      if (line.startsWith("#[")) {
        pending.push(line);
        continue;
      }
      for (const part of line.matchAll(/pub (\w+)\s*:\s*([\w:]+(?:\s*<.*>)?)/g)) {
        const optional = /^(std::option::|core::option::)?Option</.test(part[2]!) || pending.some((text) => text.includes("default")) || attributes.includes("value(default");
        const renamed = pending.map((text) => /rename\s*=\s*"([^"]+)"/.exec(text)?.[1]).find(Boolean);
        if (!optional) fields.push(renamed ?? camel(part[1]!));
      }
      pending = [];
    }
    return fields;
  };
  const found: string[] = [];
  const compositions = join(base, "🌎️hub/🧩️compositions");
  for (const folder of readdirSync(compositions).sort()) {
    const descriptor = join(compositions, folder, "🧩️component/🔣️.json");
    if (!existsSync(descriptor)) continue;
    const owner = [...owners].find((name) => name.split("\uFE0F").pop() === folder.split("\uFE0F").pop());
    if (!owner) continue;
    for (const app of JSON.parse(readFileSync(descriptor, "utf8")).manifest.apps) {
      if (app.role !== "editor") continue;
      const kind: string = app.dialect.artifactKind.split(".").pop();
      for (const item of [...(app.commands ?? []), ...(app.actions ?? [])]) {
        if (["chrome", "input"].includes(item.semantics?.audience) || Object.keys(fixture.actions).some((prefix) => item.id.startsWith(prefix))) continue;
        const held = new Set<string>([...(item.args ?? []).map((arg: { id: string }) => arg.id), ...declared(owner, kind, item.id)]);
        if (item.id === "setCamera" && !held.size) {
          found.push(`${app.id} setCamera camera`);
          continue;
        }
        const route = [...(routes.get(`${owner} ${item.id}`) ?? [])].sort((a, b) => Number(!a.path.includes(kind)) - Number(!b.path.includes(kind)))[0];
        if (!route || !route.path.includes(kind)) continue;
        const shared = (path: string) => { let at = 0; while (at < path.length && path[at] === route.path[at]) at++; return at; };
        const struct = [...(structs.get(`${owner} ${route.struct}`) ?? [])].sort((a, b) => shared(b.path) - shared(a.path))[0];
        if (!struct) continue;
        const bridged = fixture.bridged as Record<string, string | string[]>;
        const optional = (fixture.optional as Record<string, string | string[]>)[`${kind} ${item.id}`] ?? [];
        const missing = required(struct).filter((field) => !held.has(field) && !(field in fixture.fields) && !(Array.isArray(bridged[field]) && (bridged[field] as string[]).some((name) => held.has(name))) && !optional.includes(field));
        if (missing.length) found.push(`${app.id} ${item.id} ${missing.join(",")}`);
      }
    }
  }
  return found;
}

test("every field an agent-visible action requires is declared by its manifest", () => {
  expect(violations()).toEqual([]);
}, 600_000);
