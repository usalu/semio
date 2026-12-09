/**
 * 🗺️ Oracle adapter of the coverage case: an independent TypeScript resolver written from the registry contract reads the
 * published build graph, the project manifests, the playground catalog and the open tickets of the frozen workspace on its
 * own, and Ajv validates every dashboard declaration against the registry schema. The Rust registry lists, checks and
 * resolves the same workspace in process.
 *
 * @see ./🥒️.feature
 * @see ./🦀️.rs
 * @see ../../🔮️oracles/🗺️registry-resolver/🟦️.ts
 * @see https://ajv.js.org/
 */
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import Ajv2020 from "ajv/dist/2020.js";
import { existsSync, mkdirSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { buildGraphPathV1 } from "@semio-tech/repo-lib/build";
import { Oracle, type Json, type Resolved, type Selection } from "../../🔮️oracles/🗺️registry-resolver/🟦️.ts";

const VECTORS = "shared://🗺️coverage/🔣️.json";
const WORKSPACE = "shared://🎮️registry/🏗️workspace.json";
const SCHEMA = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧬️schema/🎮️registry/🔣️.json";
const PLAYGROUND_ENTRY = "<playground-entry>";

type Vectors = { policyEnv: string[]; portSharing: Record<string, string> };

/** 🧱️ Writes the frozen workspace into a fresh directory below the work directory and reads it as the independent resolver does. */
function workspace(ctx: AdapterContext): { root: string; oracle: Oracle } {
  const root = join(ctx.workDir, "workspace");
  rmSync(root, { recursive: true, force: true });
  for (const file of (JSON.parse(new TextDecoder().decode(ctx.inputBytes(WORKSPACE))) as { files: Json[] }).files) {
    const target = join(root, ...(file.path as string).split("/"));
    mkdirSync(dirname(target), { recursive: true });
    writeFileSync(target, file.json !== undefined ? JSON.stringify(file.json) : (file.text as string));
  }
  return { root, oracle: new Oracle(root, join(root, "catalog")) };
}

/** 🧫️ The committed vectors. */
function vectors(ctx: AdapterContext): Vectors {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(VECTORS))) as Vectors;
}

/** 🔠️ An object whose members are in the order of its sorted keys. */
function sorted<T>(rows: Iterable<[string, T]>): Record<string, T> {
  return Object.fromEntries([...rows].sort(([left], [right]) => (left < right ? -1 : left > right ? 1 : 0)));
}

/** 🎚️ The value a developer would pick first for a parameter that has none. */
function required(oracle: Oracle, id: string): Record<string, string | boolean> {
  return Object.fromEntries(oracle.parameters(id).filter((parameter) => parameter.required && parameter.default === undefined).map((parameter) => [parameter.id, (parameter.values as Json[] | undefined)?.[0]?.id ?? (parameter.kind === "flag" ? true : "1")]));
}

/** 🧽️ The spellings of one launch that mean the same. */
function normal(word: string): string[] {
  return word.startsWith("--projects=") ? ["-p", word.slice("--projects=".length).replaceAll("\\", "/")] : [word.replaceAll("\\", "/")];
}

/** 🪞️ One resolved process as the projection states it, the workspace written as `<workspace>`. */
function projectProcess(roots: string[], id: string, resolved: Resolved): Json {
  const hide = (text: string): string => roots.reduce((shown, root) => shown.replaceAll(root, "<workspace>"), text);
  const args = id.startsWith("playground:") ? ["repo", "run", PLAYGROUND_ENTRY] : resolved.args.flatMap(normal).map(hide);
  const env = Object.entries(resolved.env).map(([key, value]) => [key, hide(value).replaceAll("\\", "/")]).sort(([left], [right]) => (left! < right! ? -1 : 1));
  return { cmd: resolved.cmd, args, cwd: resolved.cwd, env, ready: resolved.ready ? { port: resolved.ready.port, path: resolved.ready.path ?? "" } : null };
}

/** ✅️ Dashboard declarations of manifests and open tickets that the registry schema refuses. */
function invalid(ctx: AdapterContext, oracle: Oracle): string[] {
  const schema = JSON.parse(readFileSync(join(ctx.repoRoot, SCHEMA), "utf8"));
  const ajv = new Ajv2020({ strict: false, allErrors: true });
  ajv.addSchema(schema);
  const manifest = ajv.getSchema(`${schema.$id}#/$defs/ProjectManifest`)!;
  const tickets = ajv.getSchema(`${schema.$id}#/$defs/TicketCommands`)!;
  const found: string[] = [];
  for (const project of oracle.projects.values()) {
    const document = project.manifest;
    if (!document) continue;
    const declared = (document.metadata?.semio?.dashboard ? 1 : 0) + Object.values<Json>(document.targets ?? {}).filter((target) => target.metadata?.semio?.dashboard).length;
    if (declared && !manifest(document)) found.push(`${project.root}: ${ajv.errorsText(manifest.errors)}`);
  }
  for (const [ticket, document] of oracle.tickets) if (!tickets(document)) found.push(`ticket ${ticket}: ${ajv.errorsText(tickets.errors)}`);
  return found.sort();
}

/** 🔗️ References of declarations that name nothing the sources declare. */
function dangling(oracle: Oracle): string[] {
  const wanted = oracle.ids();
  const found: string[] = [];
  const known = (reference: string | Json): boolean => {
    const run = typeof reference === "string" ? reference : reference.run;
    return wanted.has(run) || oracle.configurationIds().includes(run);
  };
  for (const project of oracle.projects.values()) {
    const block = project.manifest?.metadata?.semio?.dashboard ?? {};
    for (const [name, target] of Object.entries<Json>(project.manifest?.targets ?? {})) for (const reference of target.metadata?.semio?.dashboard?.requires ?? []) if (!known(reference)) found.push(`${project.name}:${name} requires ${JSON.stringify(reference)}`);
    for (const tool of block.tools ?? []) for (const reference of tool.requires ?? []) if (!known(reference)) found.push(`tool:${project.name}/${tool.id} requires ${JSON.stringify(reference)}`);
    for (const compound of block.compounds ?? []) for (const member of compound.members) if (!known(member)) found.push(`compound:${project.name}/${compound.id} member ${JSON.stringify(member)}`);
    for (const group of block.groups ?? []) {
      for (const target of group.targets) if (![...oracle.projects.values()].some((candidate) => candidate.targets.has(target))) found.push(`group:${project.name}/${group.id} target ${target}`);
      for (const pattern of group.projects as string[]) if (!/[*!]/.test(pattern) && !oracle.projects.has(pattern)) found.push(`group:${project.name}/${group.id} project ${pattern}`);
    }
  }
  return found.sort();
}

/** 🚪️ The ports commands claim to be ready on, with the ids that claim each. */
function claims(oracle: Oracle): Map<number, string[]> {
  const ports = new Map<number, string[]>();
  for (const [id, kind] of oracle.ids()) {
    if (kind === "ticket") continue;
    const port = oracle.resolve({ id, parameters: required(oracle, id), extraArgs: [] }).ready?.port;
    if (port !== undefined) ports.set(port, [...(ports.get(port) ?? []), id].sort());
  }
  return ports;
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "every-source-command-is-listed-and-nothing-else": {
      oracle: (ctx) => {
        const { oracle } = workspace(ctx);
        const ids = oracle.ids();
        const kinds = new Map<string, number>();
        for (const kind of ids.values()) kinds.set(kind, (kinds.get(kind) ?? 0) + 1);
        return { projection: { ids: sorted(ids), kinds: sorted(kinds) } };
      },
    },
    "the-published-graph-has-no-errors-and-no-fixture-project": {
      oracle: (ctx) => {
        const { root, oracle } = workspace(ctx);
        const graph = JSON.parse(readFileSync(buildGraphPathV1(root), "utf8")) as { errors?: unknown[]; projects: Record<string, { root: string }> };
        const names = new Map<string, number>();
        for (const project of oracle.projects.values()) if (project.manifest?.name) names.set(project.manifest.name, (names.get(project.manifest.name) ?? 0) + 1);
        return {
          projection: {
            published: existsSync(buildGraphPathV1(root)),
            errors: (graph.errors ?? []).map(String),
            fixtureProjects: Object.entries(graph.projects).filter(([, node]) => node.root.split("/").some((part) => /^[^\p{L}\p{N}]*fixtures$/u.test(part))).map(([name]) => name).sort(),
            duplicateEntries: [...names].filter(([, count]) => count > 1).map(([name]) => name).sort(),
          },
        };
      },
    },
    "the-workspace-check-reports-zero-problems": {
      oracle: (ctx) => {
        const { oracle } = workspace(ctx);
        const shared = [...claims(oracle)].filter(([, ids]) => ids.length > 1).map(([port, ids]) => `port ${port}: ${ids.join(", ")}`);
        return { projection: { problems: [...invalid(ctx, oracle), ...dangling(oracle), ...shared], sourceCommands: oracle.ids().size } };
      },
    },
    "every-declaration-is-valid-against-the-registry-schema": {
      oracle: (ctx) => ({ projection: { invalid: invalid(ctx, workspace(ctx).oracle) } }),
    },
    "every-reference-names-something-that-exists": {
      oracle: (ctx) => ({ projection: { dangling: dangling(workspace(ctx).oracle) } }),
    },
    "every-target-configuration-resolves-through-its-colon-id": {
      oracle: (ctx) => {
        const { oracle } = workspace(ctx);
        return {
          projection: {
            configurations: sorted(oracle.configurationIds().map((id): [string, Json] => {
              const resolved = oracle.resolve({ id, parameters: required(oracle, id), extraArgs: [] });
              return [id, { resolves: true, namesTheConfiguration: resolved.args.includes(id) }];
            })),
          },
        };
      },
    },
    "every-command-resolves-to-the-launch-the-oracle-states": {
      oracle: (ctx) => {
        const { root, oracle } = workspace(ctx);
        const roots = [...new Set([root, realpathSync(root)])].sort((left, right) => right.length - left.length);
        const policy = new Set(vectors(ctx).policyEnv);
        const strip = (item: Json): Json => ({ ...item, env: (item.env as [string, string][]).filter(([key]) => !policy.has(key)) });
        return {
          projection: {
            launches: sorted([...oracle.ids().keys()].map((id): [string, Json] => {
              const selection: Selection = { id, parameters: required(oracle, id), extraArgs: [] };
              const resolved = oracle.resolve(selection);
              if (resolved.members) return [id, { processes: resolved.members.map((member) => strip(projectProcess(roots, member.selection.id, member.resolved))), stop: resolved.stop }];
              return [id, { processes: [strip(projectProcess(roots, id, resolved))], requires: resolved.requires.map((reference) => reference.id) }];
            })),
          },
        };
      },
    },
    "every-ready-port-is-unique-or-documented-as-shared": {
      oracle: (ctx) => {
        const { oracle } = workspace(ctx);
        const documented = new Set(Object.keys(vectors(ctx).portSharing));
        const ports = [...claims(oracle)].sort(([left], [right]) => left - right);
        const shared = ports.filter(([, ids]) => ids.length > 1).map(([port]) => port);
        return { projection: { claims: ports.map(([port, ids]) => ({ port, ids })), shared, undocumented: shared.filter((port) => !documented.has(String(port))) } };
      },
    },
  },
});
