import bazelRule from "./⚖️rule/🔣️.json" with {type:"json"};
import unitSchema from "../🧬️schema/🔣️.json" with {type:"json"};
import {sha256V1} from "../🔏️key/🟦️.ts";
import {sortedCodePointsV1, type UnitPlanV1, type UnitV1, type UnitsPolicyV1} from "../🕸️graph/🟦️.ts";

/** 🏷️ A target or rule name that is a pure function of the unit id: readable ASCII slug plus eight hex digits of the id digest, so ids never collide after slugging. */
export function unitTargetNameV1(id: string): string {
  const slug = id.normalize("NFKD").replace(/[^A-Za-z0-9]+/g, "-").replace(/^-+|-+$/g, "").toLowerCase().slice(0, 48);
  return `unit-${slug || "x"}-${sha256V1(id).slice(0, 8)}`;
}
/** 📄️ Paths of the two small files every unit publishes below the output root: `iface.json` (interface digest, closure and artifact) and `out.json` (output digest). Dependents hash these and never the unit's sources or bulk outputs. */
export const unitInterfacePathV1 = (outputRoot: string, id: string): string => `${outputRoot}/${unitTargetNameV1(id)}/iface.json`;
export const unitOutputPathV1 = (outputRoot: string, id: string): string => `${outputRoot}/${unitTargetNameV1(id)}/out.json`;
/** 📕️ The spec file of one unit: the unit itself, which `units exec` reads. One file per unit keeps the inputs of a unit independent of every other unit. */
export const unitSpecPathV1 = (specRoot: string, id: string): string => `${specRoot}/${unitTargetNameV1(id)}.json`;
/** 📋️ The spec files of a plan (path to text). */
export function unitSpecsV1(plan: UnitPlanV1, specRoot: string): Readonly<Record<string, string>> {
  return Object.fromEntries(plan.order.map(id => [unitSpecPathV1(specRoot, id), JSON.stringify(plan.byId.get(id)!, null, 2) + "\n"] as const));
}

/** 📍 The normal Nx artifact and invocation paths from the units contract. */
export const NX_EMISSION_V1 = unitSchema.definitions.NxEmission.const;

/** 🎯️ One Nx target of a unit. `inputs` names the unit's own files and spec and, for each consumed dependency, only the published interface or output file (`dependentTasksOutputFiles`), so Nx cuts off by itself when a dependency's closure did not change. */
export type NxUnitTargetV1 = {
  readonly name: string;
  readonly unit: string;
  readonly executor: "nx:run-commands";
  readonly command: readonly string[];
  readonly cache: boolean;
  readonly inputs: readonly (string | {readonly dependentTasksOutputFiles: string; readonly transitive: false})[];
  readonly outputs: readonly string[];
  readonly dependsOn: readonly string[];
};
/** 🏹️ Emits the Nx targets of a plan, in dependency order. The command is `[...command, "exec", "--spec", <spec file>, "--out-root", outputRoot]`; `units exec` finds the files of its dependencies by the naming convention below the output root. */
export function nxUnitTargetsV1(plan: UnitPlanV1, options: {readonly outputRoot: string; readonly specRoot: string; readonly command: readonly string[]}): readonly NxUnitTargetV1[] {
  return plan.order.map(id => {
    const unit = plan.byId.get(id)!, consumed = new Set(unit.dependencies.map(dependency => dependency.use));
    const inputs: NxUnitTargetV1["inputs"][number][] = [...[...unit.sources, ...unit.inputs, unitSpecPathV1(options.specRoot, id)].map(path => `{workspaceRoot}/${path}`)];
    if (consumed.has("interface") || consumed.has("both")) inputs.push({dependentTasksOutputFiles: `**/${NX_EMISSION_V1.interface}`, transitive: false});
    if (consumed.has("implementation") || consumed.has("both")) inputs.push({dependentTasksOutputFiles: `**/${NX_EMISSION_V1.implementation}`, transitive: false});
    return {
      name: unitTargetNameV1(id), unit: id, executor: NX_EMISSION_V1.executor as NxUnitTargetV1["executor"], command: [...options.command, "exec", "--spec", unitSpecPathV1(options.specRoot, id), "--out-root", options.outputRoot], cache: true, inputs,
      outputs: [`{workspaceRoot}/${unitOutputPathV1(options.outputRoot, id)}`, ...(unit.interface ? [`{workspaceRoot}/${unitInterfacePathV1(options.outputRoot, id)}`] : [])],
      dependsOn: unit.dependencies.map(dependency => unitTargetNameV1(dependency.unit)).sort(),
    };
  });
}

const quote = (value: string): string => JSON.stringify(value);
const list = (values: readonly string[]): string => values.length ? "[" + values.map(quote).join(", ") + "]" : "[]";
/** ⚖️ The Starlark rule every unit uses. A unit consumes the `iface.json` of each interface dependency (direct only: the file carries the closure) and the `out.json` files of the whole implementation closure of each implementation dependency, so Bazel's own action cache cuts off at an unchanged interface. `dep_srcs` lists dependency sources for tools that read them (policy `bazel: sources`). */
export const UNITS_BZL_V1 = bazelRule.source;
/** 🏗️ Emits a BUILD file text with one `repo_unit` per unit, in dependency order. Sources and inputs are file labels relative to the package (the BUILD file sits at the workspace root). `declared` edges order and select in this model but add no Bazel dependency: they never enter the inputs. A unit marked `SEMIO_BAZEL_INPUTS=sources` in its environment (or, unmarked, whose dependencies have an interface kind with `bazel: sources`) also lists the sources of its whole dependency closure; `extraInputs` adds files a tool needs without keying them (Go: go.mod); `environment` is the process environment of every action (the language of the texts); the unit's own environment travels in its spec. */
export function bazelUnitsV1(plan: UnitPlanV1, options: {readonly runner: string; readonly load: string; readonly specRoot: string; readonly policy: UnitsPolicyV1; readonly environment?: Readonly<Record<string, string>>; readonly extraInputs?: (unit: UnitV1) => readonly string[]}): string {
  const lines = [`load(${quote(options.load)}, "repo_unit")`, ""], extra = options.extraInputs ?? (() => []);
  const closure = new Map<string, Set<string>>();
  const files = (id: string): Set<string> => {
    let found = closure.get(id);
    if (!found) {
      const unit = plan.byId.get(id)!;
      found = new Set([...unit.sources, ...unit.inputs, ...extra(unit)]);
      for (const dependency of unit.dependencies) for (const path of files(dependency.unit)) found.add(path);
      closure.set(id, found);
    }
    return found;
  };
  for (const id of plan.order) {
    const unit: UnitV1 = plan.byId.get(id)!, iface = unit.dependencies.filter(dependency => dependency.use === "interface" || dependency.use === "both").map(dependency => ":" + unitTargetNameV1(dependency.unit)).sort(), impl = unit.dependencies.filter(dependency => dependency.use === "implementation" || dependency.use === "both").map(dependency => ":" + unitTargetNameV1(dependency.unit)).sort();
    const environment = options.environment ?? {}, env = sortedCodePointsV1(Object.keys(environment)).map(key => `${quote(key)}: ${quote(environment[key]!)}`).join(", ");
    const own = new Set([...unit.sources, ...unit.inputs, ...extra(unit)]);
    const readsSources = unit.action.env.SEMIO_BAZEL_INPUTS === "sources" || (unit.action.env.SEMIO_BAZEL_INPUTS === undefined && unit.dependencies.some(dependency => { const kind = plan.byId.get(dependency.unit)!.interface; return dependency.use !== "declared" && kind !== null && options.policy.interfaceKinds[kind.kind]?.bazel === "sources"; }));
    const depSources = readsSources ? sortedCodePointsV1([...files(id)].filter(path => !own.has(path))) : [];
    lines.push("repo_unit(", `    name = ${quote(unitTargetNameV1(id))},`, `    unit = ${quote(id)},`, `    spec = ${quote(`${options.specRoot}/${unitTargetNameV1(id)}.json`)},`, `    srcs = ${list(sortedCodePointsV1(own))},`);
    if (depSources.length) lines.push(`    dep_srcs = ${list(depSources)},`);
    if (iface.length) lines.push(`    iface_deps = ${list(iface)},`);
    if (impl.length) lines.push(`    impl_deps = ${list(impl)},`);
    if (unit.interface) lines.push("    has_interface = True,");
    lines.push(`    toolchain = ${quote(unit.toolchain.id)},`);
    if (env) lines.push(`    env = {${env}},`);
    lines.push(`    runner = ${quote(options.runner)},`, ")", "");
  }
  return lines.join("\n");
}
