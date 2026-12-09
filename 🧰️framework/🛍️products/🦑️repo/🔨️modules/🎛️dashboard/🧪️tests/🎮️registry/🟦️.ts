/** 🎮️ Oracle adapter of the registry case. A TypeScript resolver written from fleet-plan §2.2 (not from the Rust code) derives, for the frozen fixture workspace, the commands the registry must list and the launch each selection must resolve to; Ajv judges every declaration, launch-bearing document and refusal against the registry schema; Bun's own XXH3 checks the hash the graph-reuse decision relies on, and SQLite models the project aliases and the catalogue publication phases.
 * The Rust registry is driven in process by the subject half (`🦀️.rs`): the inventory crate discovers the same workspace and the registry crate lists, resolves and checks it.
 *
 * @see ./🥒️.feature
 * @see ./🦀️.rs
 * @see ../../🧫️fixtures/🎮️registry/🏗️workspace.json
 * @see ../../🧬️schema/🎮️registry/🔣️.json
 */
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { Database } from "bun:sqlite";
import { deepStrictEqual, strictEqual } from "node:assert/strict";
import Ajv2020 from "ajv";
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve, relative } from "node:path";
import { buildGraphPathV1 } from "@semio-tech/repo-lib/build";
import {readModuleTreeSource} from "@semio-tech/framework-compiler-ts/syntax/module-tree";
import {Oracle} from "../../🔮️oracles/🗺️registry-resolver/🟦️.ts";

type Json = Record<string, any>;
const here = import.meta.dir;
const dashboard = resolve(here, "../..");
const repo = resolve(dashboard, "../../../../..");
const graphFile = relative(repo,buildGraphPathV1(repo)).replaceAll("\\","/");
const schema = JSON.parse(readFileSync(join(dashboard, "🧬️schema/🎮️registry/🔣️.json"), "utf8")) as Json;
const fixture = JSON.parse(readFileSync(join(dashboard, "🧪️tests/🧫️fixtures/🎮️registry/🏗️workspace.json"), "utf8")) as { files: Json[] };
const ajv = new (Ajv2020 as any)({ allErrors: true, strict: false });
ajv.addSchema(schema);
const validator = (name: string) => ajv.getSchema(`${schema.$id}#/$defs/${name}`) as ((value: unknown) => boolean) & { errors?: Json[] };
/** 🚨️ A mismatch the host reports as failed rather than errored. */
const failure = (message: string): Error => Object.assign(new Error(message), { name: "AssertionError" });

/** ⚖️ The assertion vocabulary of the legacy suite on node:assert, so every migrated check keeps its meaning and throws on a mismatch. */
function expect(value: any, message?: string | Error): any {
  const text = message instanceof Error ? message.message : message;
  const holds = (check: boolean, detail: string) => { if (!check) throw failure(`${text ?? "expectation"}: ${detail}`); };
  const includes = (container: any, part: any) => (typeof container === "string" ? container.includes(part) : container.some((item: any) => { try { deepStrictEqual(item, part); return true; } catch { return false; } }));
  const matchers = (negate: boolean) => ({
    toBe: (expected: any) => { if (negate) holds(!Object.is(value, expected), `${String(value)} is ${String(expected)}`); else strictEqual(value, expected, text); },
    toEqual: (expected: any) => deepStrictEqual(value, expected, text),
    toContain: (part: any) => holds(includes(value, part) !== negate, `${negate ? "contains" : "lacks"} ${String(part)}`),
    toContainEqual: (part: any) => holds(includes(value, part) !== negate, "lacks the equal item"),
    toMatch: (pattern: RegExp) => holds(pattern.test(value) !== negate, `${negate ? "matches" : "misses"} ${String(pattern)}`),
    toHaveLength: (length: number) => strictEqual(value.length, length, text),
    toBeDefined: () => holds(value !== undefined, "is undefined"),
    toBeUndefined: () => holds(value === undefined, "is defined"),
    toBeGreaterThan: (bound: number) => holds(value > bound, `${value} is not above ${bound}`),
  });
  const rejects = {
    toBe: async (expected: any) => { try { await value; } catch (error) { strictEqual(error, expected, text); return; } throw failure(`${text ?? "expectation"}: did not reject`); },
    toThrow: async (part?: string) => { try { await value; } catch (error) { if (part !== undefined) holds(String((error as Error).message).includes(part), `rejected with ${(error as Error).message}`); return; } throw failure(`${text ?? "expectation"}: did not reject`); },
  };
  return { ...matchers(false), not: matchers(true), rejects };
}


const manifestPaths = () => [...files.keys()].filter((path) => path.endsWith("project.json"));
const ticketDocuments = () => [...files.keys()].filter((path) => path.endsWith("🎮️commands.json"));

const FIXED_REPO = ["goals.list", "goals.tree", "tree.monorepo", "tree.goal", "tree.statute", "tree.territory", "statutes.catalog", "draft.start", "draft.discard", ...["all", "rust", "typescript", "go", "python", "markdown"].map((scope) => `analyze:${scope}`)];

/** 🧭️ The command ids the fixture workspace must offer, derived without the registry. */
function expectedIds(): string[] {
  const ids = new Set<string>();
  const graph = json(graphFile).projects as Json;
  const projects = new Map<string, { root: string; targets: Map<string, Json> }>();
  for (const [name, node] of Object.entries(graph)) if (existsSync(join(root, ...(node.root as string).split("/")))) projects.set(name, { root: node.root, targets: new Map(Object.entries(node.targets ?? {})) });
  for (const path of manifestPaths()) {
    const manifest = json(path);
    const project = projects.get(manifest.name) ?? { root: dirname(path) === "." ? "." : dirname(path), targets: new Map() };
    for (const target of Object.keys(manifest.targets ?? {})) project.targets.set(target, manifest.targets[target]);
    projects.set(manifest.name, project);
    const block = manifest.metadata?.semio?.dashboard ?? {};
    for (const tool of block.tools ?? []) ids.add(`tool:${manifest.name}/${tool.id}`);
    for (const compound of block.compounds ?? []) ids.add(`compound:${manifest.name}/${compound.id}`);
    for (const group of block.groups ?? []) ids.add(`group:${manifest.name}/${group.id}`);
  }
  for (const [name, project] of projects) for (const target of project.targets.keys()) ids.add(`${name}:${target}`);
  for (const row of json("catalog/🚀️playgrounds.json") as unknown as Json[]) ids.add(`playground:${row.variant}`);
  for (const path of files.keys()) {
    const ticket = /\.🧬semio\/🦑️repo\/🎫️tickets\/🎆️(\d\d)\/🌙️(\d\d)\/☀️(\d\d)\/([^/]+)\/🎫️ticket\.json$/u.exec(path);
    if (!ticket) continue;
    const id = `${ticket[1]}/${ticket[2]}/${ticket[3]}/${ticket[4]}`;
    const open = json(path).status === "open";
    for (const action of ["show", "files", open ? "close" : "reopen"]) ids.add(`repo:ticket.${action}:${id}`);
    const commands = path.replace("🎫️ticket.json", "🎮️commands.json");
    if (open && files.has(commands)) for (const entry of [...(json(commands).tools ?? []), ...(json(commands).compounds ?? [])]) ids.add(`ticket:${id}/${entry.id}`);
  }
  for (const action of FIXED_REPO) ids.add(`repo:${action}`);
  return [...ids].sort();
}


const RUNNER_ENV: Record<string, string> = { SEMIO_BUILD_TERMINAL: "false" };
const VERBS = ["setup", "start", "dev", "serve", "watch", "activate", "prepare", "run", "build", "package", "test", "smoke", "check", "typecheck", "verify", "gate", "lint", "format", "generate", "publish", "deploy", "preview", "bench", "clean"];
const verbOf = (name: string, declared?: string): string => declared ?? (VERBS.includes(name.split(/[^a-z0-9]/u)[0]!) ? name.split(/[^a-z0-9]/u)[0]! : "task");
const rootBlock = (): Json => json("📋️project.json").metadata.semio.dashboard;
const manifestOf = (project: string): Json => json(manifestPaths().find((path) => json(path).name === project)!);
const decl = (project: string, target: string): Json => manifestOf(project).targets?.[target]?.metadata?.semio?.dashboard ?? {};
const projectBlock = (project: string): Json => manifestOf(project).metadata?.semio?.dashboard ?? {};
const tickets = (id: string): Json => json(`.🧬semio/🦑️repo/🎫️tickets/🎆️${id.slice(0, 2)}/🌙️${id.slice(3, 5)}/☀️${id.slice(6, 8)}/${id.slice(9)}/🎮️commands.json`);

type Pins = Record<string, string | boolean | number>;
type Member = { run: string; parameters?: Pins; env?: Record<string, string> };
type Resolved = { commandId: string; cmd: string; args: string[]; cwd: string; env: Record<string, string>; ready?: Json; requires: Resolved[][]; verb: string };

function axesFor(verb: string, owned: Json[], nx: boolean,playground=false): Json[] {
  const effectBeyondNx = (axis: Json): boolean => Boolean(Object.keys(axis.env??{}).length || axis.args?.length || axis.valueEnv || axis.valueFlag || axis.valuePositional || (axis.values ?? []).some((value: Json) => Object.keys(value.env??{}).length || value.args?.length));
  return (rootBlock().parameters as Json[]).filter((axis) => {const scope=axis.appliesTo,selected=scope?.all===true||scope?.verbs?.includes(verb);return !owned.some((own) => own.id === axis.id) && (playground?scope?.playground===true:nx?!scope||selected:Boolean(scope)&&selected&&effectBeyondNx(axis));});
}

/** 🎛️ Applies the parameters in order (fleet-plan §2.2 "effect semantics") and returns what they contribute. */
function apply(parameters: Json[], chosen: Record<string, string | boolean | number>, values: Record<string, string>, base: Record<string, string>) {
  const out = { env: {} as Record<string, string>, buildFlags: [] as string[], args: [] as string[] };
  for (const parameter of parameters) {
    const typed = chosen[parameter.id];
    let value: string | undefined = typed === undefined ? undefined : String(typed);
    if (value === undefined && parameter.default !== undefined) value = parameter.kind === "text" ? String(parameter.default).replace(/\{([a-z0-9._-]+)\}/g, (token, name) => (name === "workspace" ? root : values[name] ?? token)) : String(parameter.default);
    if (value === undefined) {
      if (parameter.required) throw failure(`parameter ${parameter.id} is required`);
      continue;
    }
    values[parameter.id] = value;
    if (parameter.kind === "choice") {
      const entry = (parameter.values as Json[]).find((candidate) => candidate.id === value);
      if (!entry) throw failure(`no value ${value}`);
      Object.assign(out.env, entry.env ?? {});
      out.buildFlags.push(...(entry.buildFlags ?? []));
      out.args.push(...(entry.args ?? []));
    } else if (parameter.kind === "flag") {
      if (value !== "true") continue;
      Object.assign(out.env, parameter.env ?? {});
      out.buildFlags.push(...(parameter.buildFlags ?? []));
      out.args.push(...(parameter.args ?? []));
    } else if (parameter.valueEnv) out.env[parameter.valueEnv] = value;
    else if (parameter.valueFlag) out.args.push(...(parameter.valueFlag.endsWith("=") ? [`${parameter.valueFlag}${value}`] : [parameter.valueFlag, value]));
    else if (parameter.valuePositional) out.args.push(value);
  }
  void base;
  return out;
}

/** 🌱️ Extra environment that takes part in the final environment before the ready port is read, and the part that needs the port. */
const earlyEnv = (extra: Record<string, string>, values: Record<string, string>): Record<string, string> => Object.fromEntries(Object.entries(extra).filter(([, text]) => !text.includes("{port}")).map(([key, text]) => [key, expand(text, values)]));
const lateEnv = (extra: Record<string, string>, values: Record<string, string>, port?: number): Record<string, string> => Object.fromEntries(Object.entries(extra).filter(([, text]) => text.includes("{port}")).map(([key, text]) => [key, expand(text, values, port)]));
const expand = (text: string, values: Record<string, string>, port?: number): string => text.replace(/\{([a-z0-9._-]+)\}/g, (token, name) => (name === "workspace" ? root : name === "port" && port !== undefined ? String(port) : values[name] ?? token));

function resolveReady(declared: Json | undefined, env: Record<string, string>, values: Record<string, string>, parameters: Json[]): { ready?: Json; port?: number } {
  if (!declared) return {};
  let port: number | undefined = declared.port;
  const named = declared.portEnv as string | undefined;
  if (named) {
    const variable = parameters.find((parameter) => parameter.id === named)?.valueEnv as string | undefined;
    const final = env[named] ?? (variable ? env[variable] : undefined);
    const stated = final !== undefined ? expand(final, values) : values[named];
    if (stated !== undefined) port = Number(stated);
    else if (declared.port !== undefined && /^[A-Za-z_][A-Za-z0-9_]*$/u.test(named)) env[named] = String(declared.port);
  }
  return { ready: { port, path: declared.path ?? "", ...(declared.printed ? { printed: true } : {}) }, port };
}

function resolveRequires(requires: (string | Member)[] | undefined): Resolved[][] {
  return (requires ?? []).map((entry) => {
    const member: Member = typeof entry === "string" ? { run: entry } : entry;
    const launch = resolveLaunch(member.run, member.parameters ?? {}, [], {});
    for (const process of launch) for (const [key, value] of Object.entries(member.env ?? {})) process.env[key] = expand(value, {});
    return launch;
  });
}

function resolveLaunch(id: string, chosen: Pins, extra: string[], extraEnv: Record<string, string>): Resolved[] {
  const colon = id.indexOf(":");
  const kind = id.slice(0, colon);
  const rest = id.slice(colon + 1);
  if (kind === "playground") return [resolvePlayground(id, rest, chosen, extra, extraEnv)];
  if (kind === "compound" || (kind === "ticket" && ticketCompound(rest))) {
    const [owner, name] = splitOwner(kind, rest);
    const compound = (kind === "compound" ? projectBlock(owner) : tickets(owner)).compounds.find((entry: Json) => entry.id === name) as Json;
    return (compound.members as Member[]).flatMap((member) => {
      const own = resolveLaunch(member.run, { ...(member.parameters ?? {}), ...Object.fromEntries(Object.entries(chosen).filter(([key]) => !(key in (member.parameters ?? {})))) }, [], extraEnv);
      for (const process of own) for (const [key, value] of Object.entries(member.env ?? {})) process.env[key] = expand(value, {});
      return own;
    });
  }
  const env: Record<string, string> = {};
  let values: Record<string, string> = {};
  if (kind === "tool" || kind === "ticket") {
    const [owner, name] = splitOwner(kind, rest);
    const tool = (kind === "tool" ? projectBlock(owner) : tickets(owner)).tools.find((entry: Json) => entry.id === name) as Json;
    const verb = verbOf(tool.id, tool.verb);
    const parameters = [...axesFor(verb, tool.parameters ?? [], false), ...(tool.parameters ?? [])];
    const effects = apply(parameters, chosen, values, env);
    Object.assign(env, tool.env ?? {}, effects.env, earlyEnv(extraEnv, values));
    const ready = resolveReady(tool.ready, env, values, parameters);
    const command = (tool.command as string[]).map((word) => expand(word, values, ready.port));
    for (const key of Object.keys(env)) env[key] = expand(env[key]!, values, ready.port);
    Object.assign(env, lateEnv(extraEnv, values, ready.port));
    return [{ commandId: id, cmd: command[0]!, args: [...command.slice(1), ...effects.args.map((word) => expand(word, values, ready.port)), ...extra], cwd: tool.cwd ?? "", env: { ...RUNNER_ENV, ...env }, ready: ready.ready, requires: resolveRequires(tool.requires), verb }];
  }
  if (kind === "group") {
    const [owner, name] = splitOwner(kind, rest);
    const group = projectBlock(owner).groups.find((entry: Json) => entry.id === name) as Json;
    const verb = verbOf(group.targets[0]);
    const effects = apply(axesFor(verb, [], true), chosen, values, env);
    const flags = [...new Set(effects.buildFlags)];
    return [{ commandId: id, cmd: "repo", args: ["run-many", "-t", group.targets.join(","), "-p", group.projects.join(","), ...flags, ...(effects.args.length + extra.length ? ["--", ...effects.args, ...extra] : [])], cwd: "", env: { ...RUNNER_ENV, ...effects.env, ...extraEnv }, requires: [], verb }];
  }
  const configuration = id.split(":").length === 3 ? id.split(":")[2] : undefined;
  const project = configuration ? id.slice(0, id.lastIndexOf(":", id.lastIndexOf(":") - 1)) : id.slice(0, id.lastIndexOf(":"));
  const target = configuration ? id.split(":")[1]! : id.slice(id.lastIndexOf(":") + 1);
  const declared = decl(project, target);
  const verb = verbOf(target, declared.verb);
  const parameters = [...axesFor(verb, declared.parameters ?? [], true), ...(declared.parameters ?? [])];
  const effects = apply(parameters, chosen, values, env);
  Object.assign(env, effects.env, earlyEnv(extraEnv, values));
  const ready = resolveReady(declared.ready, env, values, parameters);
  for (const key of Object.keys(env)) env[key] = expand(env[key]!, values, ready.port);
  const args = [...effects.args.map((word) => expand(word, values, ready.port)), ...extra];
  const flags = [...new Set(effects.buildFlags)];
  return [{ commandId: id, cmd: "repo", args: ["run", id, ...flags, ...(args.length ? ["--", ...args] : [])], cwd: "", env: { ...RUNNER_ENV, ...env, ...lateEnv(extraEnv, values, ready.port) }, ready: ready.ready, requires: resolveRequires(declared.requires), verb }];
}

function ticketCompound(rest: string): boolean {
  const [owner, name] = splitOwner("ticket", rest);
  return Boolean(tickets(owner).compounds?.some((entry: Json) => entry.id === name));
}
function splitOwner(kind: string, rest: string): [string, string] {
  const at = rest.lastIndexOf("/");
  return [rest.slice(0, at), rest.slice(at + 1)];
}

/** 🛝️ The playground facts the registry derives from the catalog row (fleet-plan §2.2.1 amendment 8). */
function resolvePlayground(id: string, variant: string, chosen: Pins, extra: string[], extraEnv: Record<string, string>): Resolved {
  const row = (json("catalog/🚀️playgrounds.json") as unknown as Json[]).find((entry) => entry.variant === variant)!;
  const renderer = String(chosen.renderer ?? "react");
  const slot = chosen["user-slot"] === undefined ? undefined : Number(chosen["user-slot"]);
  const key = renderer === "react" ? "react" : "wgpu";
  const port = slot === undefined ? row.ports[key] : row.userPorts[key][slot - 1];
  const env: Record<string, string> = { SEMIO_PLUGIN: variant, SEMIO_RENDERER: key, S_OS_PORT: String(extraEnv.S_OS_PORT ?? port), ...(row.app ? { SEMIO_APP_ID: row.app, VITE_SEMIO_APP_ID: row.app } : {}) };
  const target = renderer === "react" ? `dev-${variant}-react-prototype` : renderer === "wgpu-native" ? `run-${variant}-native-prototype` : `dev-${variant}-wgpu-prototype`;
  const effects=apply(axesFor("dev",[],true,true),chosen,{},env),args = ["run", `@semio-tech/framework-os-dev:${target}`,...effects.buildFlags];
  if (chosen.example !== undefined) {
    const slug = (row.examples as string[]).find((candidate) => candidate === chosen.example)!;
    env.PLAYGROUND_LOCKED_EXAMPLE_ID = slug;
    if (renderer === "wgpu-native") args.push("--", "--example", slug);
  }
  if (chosen["app-role"] !== undefined) env.SEMIO_APP_ROLE = String(chosen["app-role"]);
  const flag = (name: string, fallback: boolean): boolean => (chosen[name] === undefined ? fallback : String(chosen[name]) === "true");
  let ready: Json | undefined;
  if (renderer !== "wgpu-native") {
    if (row.hub && flag("hub", false)) env.S_HUB_URL = row.hub;
    if (row.localOnly && flag("local-only", false)) env.S_LOCAL_ONLY = "1";
    const directory = slot === undefined ? row.dataDir : row.userDataDir?.replace("{N}", String(slot));
    if ((row.dataDir || row.userDataDir) && flag("data", true) && directory) env.S_DATA_DIR = `${root}/${directory}`;
    ready = { port: Number(env.S_OS_PORT), path: chosen["app-role"] === "viewer" && row.viewerPath ? row.viewerPath : "" };
  }
  if(effects.args.length){if(!args.includes("--"))args.push("--");args.push(...effects.args);}
  return { commandId: id, cmd: "repo", args: [...args, ...extra], cwd: "", env: { ...RUNNER_ENV, ...env,...effects.env,...extraEnv }, ready, requires: [], verb: "dev" };
}

/** 🧾️ The comparable form of a launch: process list with workspace-relative cwd, environment as a sorted map. */
const PLAYGROUND_ENV = ["SEMIO_APP_ID", "VITE_SEMIO_APP_ID", "S_OS_PORT", "SEMIO_PLUGIN", "SEMIO_RENDERER", "S_DATA_DIR", "S_HUB_URL", "S_LOCAL_ONLY", "PLAYGROUND_LOCKED_EXAMPLE_ID", "SEMIO_APP_ROLE", ...Object.keys(RUNNER_ENV)];
function comparable(process: Json, playground: boolean): Json {
  const env = Object.fromEntries((process.env as [string, string][]).filter(([key]) => !playground || PLAYGROUND_ENV.includes(key)).sort(([a], [b]) => a.localeCompare(b)));
  return { commandId: process.commandId, cmd: process.cmd, args: process.args, cwd: process.cwd, env, ...(process.ready ? { ready: process.ready } : {}) };
}
const expected = (resolved: Resolved): Json => comparable({ ...resolved, env: Object.entries(resolved.env) }, resolved.commandId.startsWith("playground:"));

/** 🔗️ A launch with its nested requirements; a requirement that repeats or is itself a member is listed once or not at all. */
function shapeOfResolved(own: Resolved[]): Json {
  const members = new Set(own.map((process) => process.commandId));
  const seen = new Set<string>();
  const requires: Json[] = [];
  for (const process of own) for (const need of process.requires) {
    const shape = shapeOfResolved(need);
    const key = JSON.stringify(shape);
    if (seen.has(key) || need.some((candidate) => members.has(candidate.commandId))) continue;
    seen.add(key);
    requires.push(shape);
  }
  return { processes: own.map(expected), requires };
}

function publicationAuthority() {
 const declaration=JSON.parse(readFileSync(join(dashboard,"🧪️tests/🧫️fixtures/🎮️registry/🏗️workspace.json"),"utf8")).publication,{path,charge,...locations}=declaration,publication=JSON.parse(readFileSync(join(repo,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧬️schema/📣️publication.json"),"utf8"));expect(new Ajv2020({strict:true}).compile(publication)(locations)).toBe(true);expect(graphFile).toBe(path);expect(buildGraphPathV1(root)).toBe(join(root,path));
 writeFileSync(join(root,charge),JSON.stringify({version:1,allocation:"storage-charge",owner:"repository:graph-store",bytes:1}));try{const oracle=new Oracle(root);expect(oracle.projects.has("@fixture/artifact-wav")).toBe(true);expect(oracle.problems).toEqual([]);}finally{rmSync(join(root,charge),{force:true});}
 for(const file of ["🎮️registry/🦀️.rs","📚️inventory/🦀️.rs"]){const source=readModuleTreeSource(join(dashboard,file));expect(source).toContain("graph_file");expect(source).not.toContain("cache/build/graph.json");}
}

function authoredCatalog() {
  const rows=json("catalog/🚀️playgrounds.json") as unknown as Json[];
  expect(new Oracle(root).playgrounds).toEqual([]);
  expect(new Oracle(root,join(root,"catalog")).playgrounds).toEqual(rows);
  expect(()=>new Oracle(root,join(root,"missing-catalog"))).toThrow();
  expect(()=>new Oracle(root,"catalog")).toThrow();
  const alternate=join(root,"alternate-catalog");mkdirSync(alternate);writeFileSync(join(alternate,"🚀️playgrounds.json"),JSON.stringify([{...rows[0],variant:"alternate"}]));
  expect(new Oracle(root,alternate).playgrounds.map(row=>row.variant)).toEqual(["alternate"]);
  writeFileSync(join(alternate,"🚀️playgrounds.json"),"{}");expect(()=>new Oracle(root,alternate)).toThrow();
  writeFileSync(join(alternate,"🚀️playgrounds.json"),"malformed");expect(()=>new Oracle(root,alternate)).toThrow();
}

function declarationForms() {
  const manifest = validator("ProjectManifest");
  for (const path of manifestPaths()) expect(manifest(json(path)), `${path}: ${JSON.stringify(manifest.errors)}`).toBe(true);
  const tickets = validator("TicketCommands");
  for (const path of ticketDocuments()) expect(tickets(json(path)), `${path}: ${JSON.stringify(tickets.errors)}`).toBe(true);
  const project = (dashboardBlock: Json) => ({ metadata: { semio: { dashboard: dashboardBlock } } });
  const refused: Json[] = [
    project({ tools: [{ id: "server", command: ["bun", "--version"], mcp: { server: "server", clients: { vscode: {} } } }] }),
    project({ tools: [{ id: "server", command: ["bun", "--version"], mcp: { server: "server", clients: { cursor: {} } } }] }),
    project({ groups: [{ id: "g", target: "build", projects: ["p"] }] }),
    project({ groups: [{ id: "g", targets: [], projects: ["p"] }] }),
    project({ tools: [{ id: "t", command: ["x"], ready: { port: 1, printed: true, path: "/x" } }] }),
    project({ tools: [{ id: "t", command: ["x"], env: { NX_DAEMON: "true" } }] }),
    project({ tools: [{ id: "t", command: ["x"], requires: [{ parameters: {} }] }] }),
    project({ compounds: [{ id: "c", members: [{ run: "compound:w/c" }] }] }),
    project({ compounds: [{ id: "c", members: [{ run: "a:b", surprise: 1 }] }] }),
  ];
  for (const value of refused) expect(manifest(value), JSON.stringify(value)).toBe(false);
  const accepted: Json[] = [
    project({ groups: [{ id: "g", targets: ["build", "test"], projects: ["*", "!p"] }] }),
    project({ tools: [{ id: "t", command: ["x"], ready: { port: 1, printed: true }, requires: ["a:b", { run: "a:b", parameters: { x: true }, env: { A: "{workspace}" } }] }] }),
  ];
  for (const value of accepted) expect(manifest(value), JSON.stringify(manifest.errors)).toBe(true);
}

function portClashesInCargo() {
  const tracked = (pathspec: string) => Bun.spawnSync(["git", "ls-files", "-z", "--", pathspec], { cwd: repo, stdout: "pipe" }).stdout.toString().split("\0").filter(Boolean);
  const playgrounds = new Map<number, string>();
  for (const file of tracked("*Cargo.toml")) {
    const match = /ports\s*=\s*\{\s*react\s*=\s*(\d+)\s*,\s*wgpu\s*=\s*(\d+)\s*\}/.exec(readFileSync(join(repo, file), "utf8"));
    if (match) for (const port of [Number(match[1]), Number(match[2])]) playgrounds.set(port, file);
  }
  const readyPorts = (value: unknown, found: number[] = []): number[] => {
    if (Array.isArray(value)) for (const item of value) readyPorts(item, found);
    else if (value !== null && typeof value === "object") for (const [key, item] of Object.entries(value)) {
      if (key === "ready" && item !== null && typeof item === "object" && typeof (item as Json).port === "number") found.push((item as Json).port);
      else readyPorts(item, found);
    }
    return found;
  };
  const clashes: string[] = [];
  for (const file of tracked("*project.json")) {
    const text = readFileSync(join(repo, file), "utf8");
    if (!text.includes('"ready"')) continue;
    for (const port of readyPorts(JSON.parse(text))) if (playgrounds.has(port)) clashes.push(`${port}: ${playgrounds.get(port)} and ${file}`);
  }
  expect(playgrounds.size).toBeGreaterThan(50);
  expect(clashes).toEqual([]);
}

function xxhVectors() {
  const rust = readFileSync(join(dashboard, "🧱️invocation-catalog/🧪️tests/🔬️unit/🦀️.rs"), "utf8");
  for (const input of ["", "a", "abc"]) {
    const hash = (Bun.hash as any).xxHash3(input) as bigint;
    const literal = `0x${hash.toString(16).padStart(16, "0").match(/.{4}/gu)!.join("_")}`;
    expect(rust, `vector of ${JSON.stringify(input)}`).toContain(literal);
  }
}

function buildGraphShape() {
  const graph = json(graphFile);
  const validate = validator("BuildGraph");
  expect(validate(graph), JSON.stringify(validate.errors)).toBe(true);
  expect(validate({ nodes: {}, dependencies: {} })).toBe(false);
  expect(validate({ ...graph, version: 2 })).toBe(false);
  const manifest = validator("ProjectManifest");
  const project = (effect: Json) => ({ metadata: { semio: { dashboard: { parameters: [{ id: "cache", kind: "flag", ...effect }] } } } });
  expect(manifest(project({ buildFlags: ["--skip-cache"] }))).toBe(true);
  expect(manifest(project({ nxFlags: ["--skip-nx-cache"] }))).toBe(false);
}

let root = "";
const files = new Map<string, string>();
const json = (path: string): Json => JSON.parse(files.get(path)!) as Json;
const byBytes = (left: string, right: string): number => Buffer.compare(Buffer.from(left), Buffer.from(right));

/** 🧫️ The frozen workspace copied into the work directory of the scenario, and the vector of the launches. */
function begin(ctx: AdapterContext): Json {
  root = join(ctx.workDir, "registry-oracle");
  rmSync(root, { recursive: true, force: true });
  files.clear();
  for (const file of fixture.files) {
    const text = file.json !== undefined ? JSON.stringify(file.json, null, 2) : (file.text as string);
    files.set(file.path, text);
    const target = join(root, ...(file.path as string).split("/"));
    mkdirSync(dirname(target), { recursive: true });
    writeFileSync(target, text);
  }
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes("shared://🎮️registry/🎯️launches.json")));
}

/** 🧾️ The comparable form of an independent launch. */
function comparable(process: Json, playground: boolean): Json {
  const env = Object.fromEntries((process.env as [string, string][]).filter(([key]) => !playground || PLAYGROUND_ENV.includes(key)).sort(([a], [b]) => byBytes(a, b)));
  return { commandId: process.commandId, cmd: process.cmd, args: process.args, cwd: process.cwd, env, ...(process.ready ? { ready: process.ready } : {}) };
}
const expected = (resolved: Resolved): Json => comparable({ ...resolved, env: Object.entries(resolved.env) }, resolved.commandId.startsWith("playground:"));

/** 🚀️ The launches of one scenario, resolved by the independent resolver. */
function launches(ctx: AdapterContext, scenario: string) {
  const vector = begin(ctx);
  const rows = vector.cases.filter((row: Json) => row.scenario === scenario).map((row: Json) => {
    const own = resolveLaunch(row.id, row.parameters ?? {}, row.args ?? [], row.env ?? {});
    if (own.length === 0) throw failure(`${row.id} resolves to no process`);
    return { id: row.id, parameters: Object.fromEntries(Object.entries(row.parameters ?? {}).map(([key, value]) => [key, String(value)])), shape: shapeOfResolved(own), stop: row.id === "compound:workspace/dev-shell-with-hub" ? "together" : "independent", group: row.id.startsWith("compound:") || row.id.startsWith("ticket:26/09/23/OPEN-PROBE/probe-with-hub") ? row.id : null };
  });
  return { projection: { launches: rows } };
}

/** 🔎️ The commands, ticket listings and ready addresses the sources state. */
function listing(ctx: AdapterContext) {
  begin(ctx);
  publicationAuthority();
  authoredCatalog();
  buildGraphShape();
  const tickets = [...files.keys()].flatMap((path) => {
    const ticket = /\.🧬semio\/🦑️repo\/🎫️tickets\/🎆️(\d\d)\/🌙️(\d\d)\/☀️(\d\d)\/([^/]+)\/🎫️ticket\.json$/u.exec(path);
    if (!ticket) return [];
    const id = `${ticket[1]}/${ticket[2]}/${ticket[3]}/${ticket[4]}`;
    const open = json(path).status === "open";
    return [{ id: `repo:ticket.show:${id}`, listed: open }, { id: `repo:ticket.files:${id}`, listed: open }, { id: open ? `repo:ticket.close:${id}` : `repo:ticket.reopen:${id}`, listed: true }];
  }).sort((left, right) => byBytes(left.id, right.id));
  const shellParameters = ["renderer", "example", "user-slot", "hub", "data", "local-only"];
  const catalog = json("catalog/🚀️playgrounds.json") as unknown as Json[];
  if (!shellParameters.every((id) => id !== "" && catalog.some((row) => row.variant === "shell"))) throw failure("the catalog row of the shell playground is required");
  return { projection: { ids: expectedIds().sort(byBytes), rootScriptsAreCommands: false, tickets, hubReady: { port: 8787, path: "/admin" }, hubLongRunning: true, buildLongRunning: false, printerReady: { port: 6280, path: "", printed: true }, shellOffersTheCatalogParameters: true } };
}

/** 🎚️ The axes of the root block a tool is offered, by verb, then its own parameters. */
function axesByVerb(ctx: AdapterContext) {
  const vector = begin(ctx);
  const tools = vector.axisTools.map((id: string) => {
    const [owner, name] = splitOwner("tool", id.slice("tool:".length));
    const tool = projectBlock(owner).tools.find((entry: Json) => entry.id === name) as Json;
    const own = tool.parameters ?? [];
    return { id, parameters: [...axesFor(verbOf(tool.id, tool.verb), own, false), ...own].map((parameter: Json) => parameter.id) };
  });
  return { projection: { tools } };
}

/** ⛔️ Selections the declarations do not allow; the resolver names the two kinds it can reproduce itself. */
function refusals(ctx: AdapterContext) {
  const vector = begin(ctx);
  const rows = vector.refusals.map((row: Json) => {
    if (typeof row.contains !== "string" || row.contains.length === 0) throw failure(`the refusal of ${row.id} states no problem`);
    if (row.id === "workspace:verify") {
      let refused = false;
      try { resolveLaunch(row.id, row.parameters ?? {}, row.args ?? [], row.env ?? {}); } catch { refused = true; }
      if (!refused) throw failure(`the independent resolver accepts ${row.id} with ${JSON.stringify(row.parameters ?? {})}`);
    }
    return { id: row.id, refused: true };
  });
  return { projection: { refusals: rows } };
}

/** 🧩️ Ajv judges the declarations, a broken manifest names its file and the unknown key. */
function broken(ctx: AdapterContext) {
  const vector = begin(ctx);
  declarationForms();
  const manifest = validator("ProjectManifest");
  const refused = manifest(vector.broken.manifest) === false && JSON.stringify(manifest.errors).includes(vector.broken.contains.match(/`(.*)`/)![1]);
  if (!refused) throw failure("Ajv does not refuse the single `target` key of a group");
  return { projection: { fixtureIsClean: manifestPaths().every((path) => validator("ProjectManifest")(json(path))), file: vector.broken.path, problem: vector.broken.contains, failing: true } };
}

/** 🔌️ Ports claimed by different owners, build targets the graph lacks and plugin errors the graph records. */
function ports(ctx: AdapterContext) {
  const vector = begin(ctx);
  portClashesInCargo();
  const owners = new Map<number, Set<string>>();
  const claim = (port: number, owner: string) => owners.set(port, (owners.get(port) ?? new Set()).add(owner));
  for (const project of vector.ports.projects) {
    for (const [, port] of [...project.tools, ...project.targets]) claim(port, project.name);
  }
  const playground = vector.ports.playground;
  for (const port of [playground.ports.react, playground.ports.wgpu, ...playground.userPorts.react, ...playground.userPorts.wgpu]) claim(port, `playground:${playground.variant}`);
  const graph = json(graphFile);
  const owner = graph.projects["@semio-tech/framework-os-dev"]?.targets ?? {};
  const wanted = [`dev-${playground.variant}-react-prototype`, `dev-${playground.variant}-wgpu-prototype`, `run-${playground.variant}-native-prototype`];
  return { projection: { claimedPorts: [...owners].filter(([, claimants]) => claimants.size > 1).map(([port]) => port).sort((a, b) => a - b), missingBuildTargets: wanted.filter((target) => !(target in owner)).length, pluginErrorReported: vector.ports.pluginError.length > 0 } };
}

/** 🚪️ The refused verbs and the usage text the dashboard states. */
function verbs(ctx: AdapterContext) {
  const vector = begin(ctx);
  const table = JSON.parse(readFileSync(join(dashboard, "⌨️usage/🧪️tests/🔣️.json"), "utf8")) as { prefix: string; verbs: string[] };
  const source = readFileSync(join(dashboard, "⌨️usage/🦀️.rs"), "utf8");
  const reference = (name: string): string => {
    const literal = new RegExp(`pub const ${name}: &str = ("(?:[^"\\\\]|\\\\.)*");`, "u").exec(source);
    if (!literal) throw failure(`the usage reference ${name} is not stated as one string`);
    return JSON.parse(literal[1]) as string;
  };
  const known = new Set(table.verbs.concat(["dashboard"]));
  const refused = vector.usage.unknown.map((verb: string) => ({ verb, code: known.has(verb) ? 0 : 2 }));
  const texts = [["en", reference("USAGE_EN")], ["de", reference("USAGE_DE")]].map(([language, help]) => ({
    language,
    verbsNamed: vector.usage.verbs.map((verb: string) => help.includes(`${table.prefix} ${verb}`)),
    flagNamed: help.includes(`${table.prefix} [--language`),
    closingNamed: language === "en" ? help.includes(vector.usage.closing) : null,
    repeatedPrefix: help.includes(`${table.prefix} dashboard`),
  }));
  return { projection: { refused, usage: texts } };
}

/** ⏱️ Which axes an appliesTo scope allows and whether a command offers the axis. */
function processAxes(ctx: AdapterContext) {
  begin(ctx);
  const document = JSON.parse(new TextDecoder().decode(ctx.inputBytes("shared://🎮️registry/🎯️axes.json")));
  const manifest = validator("ProjectManifest");
  const withScope = (scope: Json, verb = "build") => ({ metadata: { semio: { dashboard: { parameters: [{ id: "scope", kind: "text", appliesTo: scope, valueEnv: "SCOPE_VALUE" }], tools: [{ id: "subject", verb, command: ["bun", "--version"] }] } } } });
  const scopes = (["accepted", "rejected"] as const).flatMap((set) => document[set].map((scope: Json, index: number) => {
    const accepted = manifest(withScope(scope)) as boolean;
    if (accepted !== (set === "accepted")) throw failure(`Ajv ${accepted ? "accepts" : "refuses"} ${JSON.stringify(scope)}`);
    return { set, index, accepted };
  }));
  const effectBeyondNx = (axis: Json): boolean => Boolean(Object.keys(axis.env ?? {}).length || axis.args?.length || axis.valueEnv || axis.valueFlag || axis.valuePositional || (axis.values ?? []).some((value: Json) => Object.keys(value.env ?? {}).length || value.args?.length));
  const cases = document.cases.map((row: Json, index: number) => {
    const axis = row.parameter, scope = axis.appliesTo, selected = scope?.all === true || scope?.verbs?.includes(row.verb);
    const offered = row.command === "playground" ? scope?.playground === true : row.command === "target" ? !scope || selected : Boolean(scope) && selected && effectBeyondNx(axis);
    if (offered !== row.expected) throw failure(`axis case ${index} is ${offered ? "offered" : "withheld"} by the independent rule, the vector states ${row.expected}`);
    return { index, offered };
  });
  return { projection: { scopes, cases } };
}

/** 🏷️ Project aliases fold by manifest ownership; SQLite models the folding. */
function aliases(ctx: AdapterContext) {
  begin(ctx);
  const contract = JSON.parse(new TextDecoder().decode(ctx.inputBytes("shared://🎮️registry/project-aliases.json")));
  const cases = contract.cases.map((row: Json, index: number) => {
    const db = new Database(":memory:");
    try {
      db.run("CREATE TABLE projects(name TEXT PRIMARY KEY, root TEXT NOT NULL)");
      for (const [name, directory] of contract.graph) db.run("INSERT OR REPLACE INTO projects VALUES (?,?)", [name, directory]);
      let conflicts = 0;
      for (const [declared, directory] of row.manifests) {
        const first = (db.query("SELECT MIN(name) AS name FROM projects WHERE root=?").get(directory) as { name: string | null }).name;
        const name = declared || first || (directory === "." ? "workspace" : directory.split("/").pop());
        if (db.query("SELECT 1 AS found FROM projects WHERE name=? AND root<>?").get(name, directory)) { conflicts += 1; continue; }
        db.run("DELETE FROM projects WHERE root=?", [directory]);
        db.run("INSERT INTO projects VALUES (?,?)", [name, directory]);
      }
      const projects = (db.query("SELECT name, root FROM projects ORDER BY name").all() as { name: string; root: string }[]).map((project) => [project.name, project.root]);
      deepStrictEqual(projects, row.expected, `aliases case ${index}`);
      strictEqual(conflicts, row.conflicts, `aliases case ${index} conflicts`);
      return { index, projects, conflicts };
    } finally { db.close(); }
  });
  return { projection: { cases } };
}

/** 📚️ The phases and generations of the catalogue publication; SQLite models the physical manifests, the cache and the candidates. */
function publication(ctx: AdapterContext) {
  begin(ctx);
  const contract = JSON.parse(new TextDecoder().decode(ctx.inputBytes("shared://🎮️registry/catalogue-publication.json")));
  const manifests = fixture.files.filter((file) => file.path.endsWith("📋️project.json") && file.json !== undefined).map((file) => [file.path, JSON.stringify(sorted(file.json))]);
  const graph = fixture.files.find((file) => file.path.endsWith("/canonical.json"))!.json as Json;
  const cases = contract.cases.map((row: Json) => {
    const db = new Database(":memory:");
    try {
      db.run("CREATE TABLE physical(path TEXT PRIMARY KEY, body TEXT)");
      db.run("CREATE TABLE cached(path TEXT PRIMARY KEY, body TEXT)");
      db.run("CREATE TABLE candidates(path TEXT PRIMARY KEY)");
      db.run("CREATE VIEW sources AS SELECT * FROM physical WHERE path IN candidates");
      for (const [path, body] of manifests) db.run("INSERT INTO physical VALUES (?,?)", [path, body]);
      if (row.warm) db.run("INSERT INTO cached SELECT * FROM physical");
      const roots = Object.values(graph.projects).map((project: any) => project.root as string);
      for (const path of ["📋️project.json", ...roots.map((directory) => (directory === "." ? "📋️project.json" : `${directory}/📋️project.json`))]) db.run("INSERT OR IGNORE INTO candidates VALUES (?)", [path]);
      db.run("INSERT OR IGNORE INTO candidates SELECT path FROM cached");
      if (row.addition) db.run("INSERT OR REPLACE INTO physical VALUES (?,?)", [row.addition.path, JSON.stringify(sorted(row.addition.manifest))]);
      const changed = !row.warm || (db.query("SELECT EXISTS(SELECT * FROM sources EXCEPT SELECT * FROM cached) OR EXISTS(SELECT * FROM cached EXCEPT SELECT * FROM sources) AS changed").get() as { changed: number }).changed === 1;
      const discovered = (db.query("SELECT EXISTS(SELECT path FROM physical EXCEPT SELECT path FROM sources) AS found").get() as { found: number }).found;
      const generation = Number(changed) + discovered;
      const phases = ["known", ...(changed ? ["sources"] : []), "complete"];
      const generations = [0, ...(changed ? [1] : []), generation];
      deepStrictEqual(phases, row.phases, row.name);
      deepStrictEqual(generations, row.generation, row.name);
      strictEqual(1 + generation, row.projections, row.name);
      strictEqual(generation === 0, row.shared, row.name);
      return { name: row.name, phases, generation: generations, projections: 1 + generation, shared: generation === 0 };
    } finally { db.close(); }
  });
  return { projection: { cases } };
}

/** 🔑️ A JSON value with its object keys in byte order, the form Python's `sort_keys` stores. */
function sorted(value: any): any {
  if (Array.isArray(value)) return value.map(sorted);
  if (value !== null && typeof value === "object") return Object.fromEntries(Object.keys(value).sort(byBytes).map((key) => [key, sorted(value[key])]));
  return value;
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "the-registry-lists-exactly-the-commands-its-sources-declare": { oracle: listing },
    "a-selection-resolves-to-the-launch-the-declarations-state": { oracle: (ctx) => { xxhVectors(); return launches(ctx, "resolve"); } },
    "global-axes-reach-tools-by-verb-and-nx-flags-stay-with-nx": { oracle: axesByVerb },
    "requirements-and-compound-members-pin-parameters-and-environment": { oracle: (ctx) => launches(ctx, "pins") },
    "playground-facts-come-from-the-catalog-row-of-the-plugin": { oracle: (ctx) => launches(ctx, "playground") },
    "free-extra-environment-and-arguments-reach-the-launch": { oracle: (ctx) => launches(ctx, "extra") },
    "a-selection-the-declarations-do-not-allow-is-refused-before-anything-starts": { oracle: refusals },
    "declarations-that-break-the-schema-are-reported-with-their-file": { oracle: broken },
    "two-services-never-claim-one-port-and-the-graph-is-whole": { oracle: ports },
    "semio-has-only-the-dashboard-verbs": { oracle: verbs },
    "a-process-time-limit-reaches-every-authored-command-verb": { oracle: processAxes },
    "project-aliases-follow-manifest-ownership": { oracle: aliases },
    "an-unchanged-catalogue-keeps-its-projection-across-discovery": { oracle: publication },
  },
});
