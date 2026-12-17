import{fileURLToPath}from"node:url";
import{relative}from"node:path";
import{parseBuildInvocationV1,buildInvocationRequestsHelpV1}from"../../🧭️invocation/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import {pinnedGraphQueryV1,sealedCurrentReadV1} from "../../🕸️graph/🚦️current/🟦️.ts";
import routing from "./🔣️.json" with {type:"json"};
import catalogue from "../../⚙️operations/🔣️catalog.json" with {type:"json"};

type Kernel = keyof typeof schema.properties.kernels.const;
const routes = new Map(catalogue.operations.map(row => [row.name, row.kernel as Kernel]));
const ledger = new Set(["status", "gc", "verify", "dedupe", "cas"]);

function selection(args: readonly string[], environment: Readonly<Record<string, string | undefined>>) {
 const parsed = parseBuildInvocationV1(args, environment), selected = parsed.args;
 const [verb = "", subcommand = ""] = selected;
 const boundary = selected.indexOf("--");
 const head = boundary < 0 ? selected : selected.slice(0, boundary);
 const dashboard = verb === "run" && subcommand.startsWith("@semio-tech/repo-dashboard-rs:");
 let kind: Kernel = routes.get(verb) ?? "runtime";
 if (dashboard) kind = "runtime";
 else if (buildInvocationRequestsHelpV1(head)) kind = "preflight";
 else if (pinnedGraphQueryV1(selected,environment)) kind = "graph-pinned";
 else if (sealedCurrentReadV1(selected, parsed.graphPolicy===undefined?environment:{...environment,SEMIO_BUILD_GRAPH_POLICY:parsed.graphPolicy})) kind = "graph-current";
 else if (verb === "cache" && ledger.has(subcommand) && !head.includes("--tasks")) kind = "cache-ledger";
 return {kind, verb, selected};
}

function readsGraph({kind, verb}: ReturnType<typeof selection>): boolean {
 const policy = schema.properties.graph.const;
 return policy.kinds.includes(kind) && !policy.freeVerbs.includes(verb);
}

/** 🔑️ Names a kernel entry by its path below the repository root that owns this module, so the door that pins it and the command that looks it up agree whether the command runs on the live tree or on a snapshot of it. */
export function repositoryCommandKernelKeyV1(entry: string): string {
 return relative(fileURLToPath(new URL("../".repeat(8), import.meta.url)), entry).split("\\").join("/");
}

/** 🧭️ Selects the captured build implementation before opening its import graph. */
export function repositoryCommandKernelV1(args: readonly string[], environment: Readonly<Record<string,string|undefined>> = process.env): Readonly<{kind: Kernel; entry: string}> {
 const {kind} = selection(args, environment);
 return Object.freeze({kind, entry: kernelEntry(kind)});
}

function kernelEntry(kind: Kernel): string {
 return fileURLToPath(new URL("../" + schema.properties.kernels.const[kind], import.meta.url));
}

function hasExplicitRemoteTargetV1(args: readonly string[]): boolean {
 const rule = schema.properties.nesting.const.namedFleetRun;
 let target: string | undefined;
 for (let at=2; at<args.length && args[at]!=="--"; at++){
  const argument=args[at]!,equals=argument.indexOf("="),option=equals<0?argument:argument.slice(0,equals);
  if(!rule.options.includes(option))continue;
  const value=equals<0?args[++at]:argument.slice(equals+1);
  if(option===rule.targetOption)target=value;
 }
 return target!==undefined&&target!==""&&target!==rule.automaticTarget&&!target.startsWith("-");
}

/** 🧩️ Selects the kernel closure a sealed invocation may use. A named fleet run has no local command fallback. */
export function repositoryCommandPartitionPlanV1(args: readonly string[], environment: Readonly<Record<string,string|undefined>> = process.env) {
 const {kind, selected} = selection(args, environment), rule = schema.properties.nesting.const.namedFleetRun;
 const namedFleetRun = kind === rule.kernel && selected[0] === rule.command && selected[1] === rule.subcommand
  && hasExplicitRemoteTargetV1(selected);
 return {entry: kernelEntry(kind), requiresAllKernels: repositoryCommandKindNestsV1(kind) && !namedFleetRun, namedFleetRun};
}

/** 🕸️ Reports whether this invocation reads the project graph. */
export function repositoryCommandReadsGraphV1(args: readonly string[], environment: Readonly<Record<string,string|undefined>> = process.env): boolean {
 return readsGraph(selection(args, environment));
}

/** 🪆️ Whether a kernel kind runs other repo commands as children, so its front door pins every kernel of the table instead of its own: a nested front door is admitted strictly to the group its parent pinned, never to a moving pointer, and `repo test-file` (runtime) that runs `repo run` (task) must therefore pin the task kernel too. Declared by `nesting` of the schema.
 * @see ../../🏛️sealed/🚦️trampoline/🟦️.ts the front door that pins, ./🧪️tests/🟦️.ts */
export function repositoryCommandKindNestsV1(kind: string): boolean {
 return (schema.properties.nesting.const.kinds as readonly string[]).includes(kind);
}

/** 🐏️ Selects the declared memory cap for this kernel and graph operation. */
export function repositoryCommandMemoryCappedV1(args: readonly string[], environment: Readonly<Record<string,string|undefined>> = process.env): boolean {
 const route = selection(args, environment);
 return readsGraph(route) || schema.properties.capped.const.kinds.includes(route.kind);
}

/** 🗺️ Describes the default captured route for every operation in catalogue order. */
export function defaultBuildRoutesV1() {
 const operations = catalogue.operations.map(row => {
  const operation = row.name;
  const nativeHandlers = row.nativeHandlers ?? [];
  const kernel = routes.get(operation)!;
  const graph = readsGraph({kind: kernel, verb: operation});
  const subcommands=(row.subcommands??[]).map((sub:{name:string;flags?:readonly string[]|undefined})=>({name:sub.name,flags:sub.flags??row.flags}));
  return {operation, requires:row.requires, ...row.toolRequirements?{toolRequirements:row.toolRequirements}:{}, kernel, module: schema.properties.kernels.const[kernel], nativeHandlers, nativeGraphRequests:row.nativeGraphRequests??[], flags:row.flags,subcommands,dryRun:row.dryRun,progress:row.progress,cancellable:row.cancellable,readsGraph: graph, memoryCapped: graph || schema.properties.capped.const.kinds.includes(kernel)};
 });
 const globalFlags=catalogue.flags.filter(flag=>!flag.operations).map(flag=>flag.name);
 return {version: 1, globalFlags, examples:routing.cases, operations};
}
