//#region 🧲️Header

// 2026 Ueli Saluz <ueli@semio-tech.com>

//#endregion 🧲️Header

//#region 🔌️Adapters
import { readFileSync } from "node:fs";
import { join } from "node:path";
import Ajv2020 from "ajv/dist/2020";
import { defineTestAdapter } from "../../../../../../📦️packages/🟦️typescript/🧪️test/🔌️adapter/🟦️.ts";
//#endregion 🔌️Adapters

//#region 🧭️Oracle

/**
 * 🧭️ Independent TypeScript derivation of the build surface from the neutral catalogue and the authored policy, validated by Ajv.
 * It shares no code with the Rust implementation: both read the same two authored files, and the golden vectors decide.
 */
const modules = join(import.meta.dir, "../../..");
const read = (...segments: string[]): any => JSON.parse(readFileSync(join(modules, ...segments), "utf8"));
const backendIds: string[] = read("📚️library", "🏗️build", "🔌️backends", "📋️registry", "🔣️.json").backends.map((row: any) => row.id);
const catalogue = JSON.parse(readFileSync(join(modules, "📚️library", "🏗️build", "⚙️operations", "🔣️catalog.json"), "utf8").replaceAll("{backends}", backendIds.join("|")));
const policy = read("🔌️mcp", "🖼️assets", "🏗️build-surface.json");
const golden = read("🔌️mcp", "🧪️tests", "🧫️fixtures", "🏗️build-surface.json");

const closedValues = (valueName?: string): string[] | undefined => {
  if (!valueName || !valueName.includes("|")) return undefined;
  const values = valueName.split("|");
  return values.some((value) => value === "" || /[\[\]<>=, ]/.test(value)) ? undefined : values;
};
const property = (flag: string): string => flag.replace(/^--/, "").replaceAll("-", "_");
const both = (text: { en: string; de: string }): string => `EN: ${text.en}\nDE: ${text.de}`;

function toolName(spec: any): string {
  return spec.name ?? [spec.operation, spec.subcommand].filter(Boolean).join("_").replaceAll("-", "_");
}

function flagsOf(spec: any): string[] {
  const operation = catalogue.operations.find((row: any) => row.name === spec.operation);
  if (spec.flags) return spec.flags;
  if (spec.subcommand) {
    const sub = operation.subcommands.find((row: any) => row.name === spec.subcommand);
    if (sub.flags) return sub.flags;
  }
  return operation.flags;
}

function inputSchema(spec: any): Record<string, unknown> {
  const properties: Record<string, unknown> = {};
  const required: string[] = [];
  for (const positional of spec.positional ?? []) {
    if (positional.argv) properties[positional.name] = { type: "array", items: { type: "string", ...(positional.allowEmpty ? {} : { minLength: 1 }) }, minItems: 1, maxItems: policy.limits.maxArguments };
    else if (positional.enum) properties[positional.name] = { type: "string", enum: positional.enum };
    else properties[positional.name] = { type: "string", minLength: 1, pattern: positional.pattern ?? "^[^-]" };
    if (!positional.optional) required.push(positional.name);
  }
  const bound = Object.keys(spec.bind ?? {});
  const omitted = policy.omittedFlags.map((row: any) => row.flag);
  for (const flag of flagsOf(spec).filter((name) => !bound.includes(name) && !omitted.includes(name))) {
    const row = catalogue.flags.find((candidate: any) => candidate.name === flag && (candidate.operations ?? []).includes(spec.operation)) ?? catalogue.flags.find((candidate: any) => candidate.name === flag);
    const override = policy.flagTypes[flag];
    let schema: Record<string, unknown>;
    if (row.value === "none") schema = { type: "boolean" };
    else if (override?.type === "enum") schema = {type:"string", enum:override.items};
    else if (override?.type === "integer") schema = { type: "integer", minimum: override.minimum, maximum: override.maximum };
    else if (override?.type === "list") schema = { type: "array", minItems: 1, uniqueItems: true, items: { type: "string", minLength: 1, ...(override.closed ? { enum: closedValues(row.valueName) } : override.items ? { enum: override.items } : {}) } };
    else if (closedValues(row.valueName)) schema = { type: "string", enum: closedValues(row.valueName) };
    else schema = { type: "string", minLength: 1 };
    properties[property(flag)] = schema;
    if ((spec.required ?? []).includes(flag)) required.push(property(flag));
  }
  for (const name of spec.environment ?? []) properties[name] = { type: "string", enum: policy.environment[name].enum };
  for (const global of policy.globals) properties[global.input] = { type: "string", enum: closedValues(catalogue.flags.find((row: any) => row.name === global.flag).valueName) };
  properties[policy.identity.argument] = { type: "string", minLength: 1, pattern: policy.identity.pattern };
  const excluded = spec.exclusiveFlags?.map(property) as string[] | undefined;
  const conflicts = excluded?.flatMap((left,index)=>excluded.slice(index+1).map(right=>({
   required:[left,right],properties:{[left]:{const:true},[right]:{const:true}},
  })));
  return {
    type: "object", properties, required, additionalProperties: false,
    ...(spec.anyOf ? { anyOf: spec.anyOf.map((group: string[]) => ({ required: group.map(property) })) } : {}),
    ...(conflicts ? { not: { anyOf:conflicts } } : {})
  };
}

function fleetSchemas(): Map<string, Record<string, unknown>> {
  const result = new Map<string, Record<string, unknown>>(), fleet = policy.fleet;
  for (const [id, route] of Object.entries<any>(fleet.routes)) {
    const [verb, sub] = id.split(" "), operation = catalogue.operations.find((row: any) => row.name === verb);
    const remote = sub ? (operation.subcommands?.find((row: any) => row.name === sub)?.remote ?? (operation.remote?.verb === sub ? operation.remote : undefined)) : operation.remote;
    const props: Record<string, unknown> = {}, required: string[] = [];
    for (const {name, type, enum: choices, minimum, maximum, pattern, required: needed} of fleet.controls) {
      props[name] = {type, enum: choices, minimum: name === "memory_megabytes" ? remote.memoryMegabytes : minimum,
        maximum: name === "seconds" ? Math.min(maximum, remote.seconds) : maximum, pattern};
      if (needed) required.push(name);
    }
    for (const arg of remote.arguments.filter((arg:any) => route.arguments.includes(arg.name))) {
      const length = fleet.maximumArgumentCharacters;
      if (arg.kind === "flag") props[arg.name] = {type:"boolean"};
      else if (arg.kind === "choice") props[arg.name] = {enum:arg.values};
      else if (arg.kind === "token") props[arg.name] = {type:"string", pattern:arg.pattern, minLength:1, maxLength:length};
      else {
        const path = arg.kind === "paths", limit = path ? fleet.maximumPaths : fleet.maximumWords;
        const pattern = path ? fleet.pathPattern : arg.kind === "names" ? fleet.namePattern : fleet.wordPattern;
        props[arg.name] = {type:"array", minItems:arg.min ?? 0, maxItems:Math.min(arg.max ?? limit,limit), items:{type:"string",pattern,minLength:1,maxLength:length}};
      }
      if (arg.min) required.push(arg.name);
    }
    const language = policy.globals.find((row:any) => row.flag === "--language");
    props[language.input] = {enum: closedValues(catalogue.flags.find((row:any) => row.name === language.flag).valueName)};
    props[policy.identity.argument] = {type:"string", pattern:policy.identity.pattern};
    result.set(route.name ?? "fleet_run_"+id.replaceAll(/[ -]/g,"_"), {type:"object",properties:props,required,additionalProperties:false,
      anyOf:[{not:{required:["headroom_megabytes"]}},{properties:{worker:{const:"any"}}}]});
  }
  return result;
}

/** ⚖️ Every catalogue row is exposed or excluded with a reason in both languages. */
function uncovered(): string[] {
  const accounted = new Set<string>([...policy.tools, ...policy.excluded].map((row: any) => `${row.operation} ${row.subcommand ?? ""}`));
  if(fleetSchemas().size) accounted.add("fleet run");
  const missing: string[] = [];
  for (const operation of catalogue.operations) {
    for (const sub of operation.subcommands?.length ? operation.subcommands : [{ name: "" }]) {
      if (!accounted.has(`${operation.name} ${sub.name}`) && !accounted.has(`${operation.name} `)) missing.push(`${operation.name} ${sub.name}`.trim());
    }
  }
  return missing;
}

//#endregion 🧭️Oracle

//#region 🧪️Cases

const names = (): string[] => [...policy.tools.map(toolName), ...fleetSchemas().keys()].sort();
const owned = (operation: string): boolean => (catalogue.operations.find((row: any) => row.name === operation)?.nativeHandlers ?? []).length > 0;
const routeOperation = (name: string): string => policy.tools.find((spec: any) => toolName(spec) === name)?.operation ?? "fleet";
const validators = (): Map<string, ((data: unknown) => boolean) & { errors?: unknown }> => {
  const ajv = new Ajv2020({ strict: false });
  const compiled = new Map<string, ((data: unknown) => boolean) & { errors?: unknown }>(policy.tools.map((spec: any) => [toolName(spec), ajv.compile(inputSchema(spec))]));
  for (const [name, schema] of fleetSchemas()) compiled.set(name, ajv.compile(schema));
  return compiled;
};
const declaredPriorities = (): [string, string][] => policy.tools.filter((row: any) => row.priority !== undefined).map((row: any): [string, string] => [toolName(row), row.priority]).sort();

/** 🟦️ Ajv and the independent derivation project every scenario of the build surface. */
export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "tool-set": { oracle: () => ({ projection: { tools: names(), uncovered: uncovered() } }) },
    "argument-verdicts": {
      oracle: () => {
        const compiled = validators();
        return { projection: golden.vectors.map((vector: any) => ({ id: vector.id, valid: compiled.get(vector.tool)!(vector.arguments) === true })) };
      },
    },
    "queries-read-the-sealed-graph": {
      oracle: () => ({
        projection: ["show_projects", "show_project", "show_targets", "graph"].map((name) => {
          const spec = policy.tools.find((row: any) => toolName(row) === name);
          return { tool: name, graphPolicyDefault: spec.defaults["--graph-policy"], bindsJson: spec.bind["--json"] === true };
        }),
      }),
    },
    "agent-attribution": {
      oracle: () => ({
        projection: {
          argument: policy.identity.argument,
          sessionVariable: policy.identity.environment.session,
          agentOfCall: validators().get("run")!({ target: "a:b", agent: "alpha" }) === true ? "alpha" : null,
          callSetsSessionVariable: Object.values<any>(policy.environment).some((row) => row.variable === policy.identity.environment.session),
          stripped: policy.strip,
        },
      }),
    },
    cancellation: { oracle: () => ({ projection: { cancelGraceMs: policy.limits.cancelGraceMs, progressIntervalMs: policy.limits.progressIntervalMs, heartbeatMs: policy.limits.heartbeatMs } }) },
    "native-owner": {
      oracle: () => ({
        projection: {
          nativeTools: names().filter((name) => owned(routeOperation(name))),
          ownTools: names().filter((name) => !owned(routeOperation(name))),
        },
      }),
    },
    "lease-priority": {
      oracle: () => {
        const declared = declaredPriorities();
        return {
          projection: {
            variable: policy.priority.variable,
            background: declared.filter(([, priority]) => priority === "background").map(([name]) => name),
            others: declared.filter(([, priority]) => priority !== "background").map(([name]) => name),
          },
        };
      },
    },
  },
});

//#endregion 🧪️Cases
