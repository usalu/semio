import {mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname, isAbsolute, join, resolve} from "node:path";
import {bazelUnitsV1, nxUnitTargetsV1, NX_EMISSION_V1, UNITS_BZL_V1, unitSpecPathV1, unitSpecsV1, unitTargetNameV1} from "../🏗️emit/🟦️.ts";
import {fileUnitsStoreV1, memoryUnitsStoreV1, runUnitsV1, unitsMessageV1, type ExecuteOutcomeV1, type ExecuteRequestV1, type UnitsRunResultV1} from "../🏃️engine/🟦️.ts";
import {goOverlayInventoryV1, goUnitExecutorV1, planGoUnitsV1, type GoBuildContextV1, type GoWorkspaceSnapshotV1} from "../🐹️go/🟦️.ts";
import {cmakeReplyToCppProjectV1, cppUnitExecutorV1, planCppUnitsV1, type CppProjectV1} from "../🛠️cpp/🟦️.ts";
import {dotnetUnitExecutorV1, planDotnetUnitsV1, runDotnetUnitToolV1} from "../🔷️dotnet/🟦️.ts";
import {planTexUnitsV1, texUnitExecutorV1} from "../📓️tex/🟦️.ts";
import {planWitUnitsV1, witUnitExecutorV1} from "../🕸️wit/🟦️.ts";
import {planPythonUnitsV1, pythonUnitExecutorV1, type PythonModuleV1} from "../🐍️python/🟦️.ts";
import {canonicalJsonV1, interfaceClosureV1, outputClosureV1, sha256V1, unitInterfaceFileV1, unitKeyV1, type UnitResultFactsV1} from "../🔏️key/🟦️.ts";
import {compareCodePointsV1, planUnitsV1, projectUnitPlanV1, readUnitGraphV1, readUnitsPolicyV1, unitsSchemaFailuresV1, type UnitGraphV1, type UnitV1, type UnitsPolicyV1} from "../🕸️graph/🟦️.ts";
import {matchesUnitSourceV1, unitSourcesV1} from "../📁️inventory/🟦️.ts";
import {profilePhaseV1} from "../../⏱️profile/🟨️.mjs";
import type {NativePlanContextV1, NativeUnitPlanV1} from "./🚏️plan/🟦️.ts";
import type {CanonicalGoLayout} from "../../../🔍️discovery/🐹️go-layout/🟦️.ts";
import policyDocument from "../🔣️.json" with {type: "json"};
import tectonicToolchain from "../../../../../../📓️print/🔨️modules/🖨️tectonic-template-compilation/🔧️toolchain/🔣️.json" with {type:"json"};
import {writeResultLineV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

const policy: UnitsPolicyV1 = readUnitsPolicyV1(policyDocument);
const sourceLanguages = ["go", "python", "dotnet", "cpp", "wit", "tex"] as const;
type SourceLanguage = typeof sourceLanguages[number];
const both = (english: string, german: string): string => `${english}\n${german}`;
const operations = ["plan", "run", "emit", "exec"] as const;
const valuedOptions = Object.freeze(["--for", "--root", "--out", "--out-root", "--spec", "--iface", "--iface-dep", "--impl-dep", "--concurrency", "--only", "--receipts", "--file", "--language"]);
const plainOptions = Object.freeze(["--json"]);
const repeatable = new Set(["--iface-dep", "--impl-dep", "--only"]);

/** 🚩️ The option names `repo units` accepts, so the operations catalogue can be checked against the parser. */
export function unitsOptionNamesV1(): {readonly valued: readonly string[]; readonly plain: readonly string[]} {return {valued: valuedOptions, plain: plainOptions};}

/** 📝️ The closed arguments of `repo units`. */
export type UnitsArgumentsV1 = Readonly<{
  operation: typeof operations[number]; target: "nx" | "bazel" | undefined; for: SourceLanguage | undefined; root: string | undefined; out: string | undefined; outRoot: string | undefined; spec: string | undefined; iface: string | undefined;
  ifaceDeps: readonly string[]; implDeps: readonly string[]; jobs: number; only: readonly string[]; store: string | undefined; file: string | undefined; json: boolean; language: "en" | "de" | undefined;
}>;

/** 🧷️ Reads `units plan|run|emit|exec` with its options; every unknown or repeated (non-repeatable) option is refused in both languages. */
export function unitsArgumentsV1(args: readonly string[]): UnitsArgumentsV1 {
  const usage = both("Expected repo units plan|run --for=go|python | emit nx|bazel --for=go|python --out=<dir> | exec --spec=<file> --out=<file> [options]", "Erwartet: repo units plan|run --for=go|python | emit nx|bazel --for=go|python --out=<Verzeichnis> | exec --spec=<Datei> --out=<Datei> [Optionen]");
  const operation = args[0] as typeof operations[number];
  if (!operations.includes(operation)) throw Error(usage);
  let index = 1, target: "nx" | "bazel" | undefined;
  if (operation === "emit") {
    if (args[1] !== "nx" && args[1] !== "bazel") throw Error(usage);
    target = args[1]; index = 2;
  }
  const values = new Map<string, string[]>(), flags = new Set<string>(), valued = new Set(valuedOptions), plain = new Set(plainOptions);
  for (; index < args.length; index++) {
    const argument = args[index]!, cut = argument.indexOf("="), name = cut < 0 ? argument : argument.slice(0, cut);
    if (valued.has(name)) {
      const value = cut < 0 ? args[++index] : argument.slice(cut + 1);
      if (!value || value.startsWith("--")) throw Error(both(`Option ${name} needs a value`, `Option ${name} braucht einen Wert`));
      if (values.has(name) && !repeatable.has(name)) throw Error(both(`Repeated option: ${name}`, `Wiederholte Option: ${name}`));
      values.set(name, [...(values.get(name) ?? []), value]);
    } else if (plain.has(name) && cut < 0) {
      if (flags.has(name)) throw Error(both(`Repeated option: ${name}`, `Wiederholte Option: ${name}`));
      flags.add(name);
    } else throw Error(both(`Unknown units option: ${argument}`, `Unbekannte Option für units: ${argument}`));
  }
  const one = (name: string): string | undefined => values.get(name)?.[0], language = one("--language"), source = one("--for"), jobs = one("--concurrency") === undefined ? 1 : Number(one("--concurrency"));
  if (language !== undefined && language !== "en" && language !== "de") throw Error(both(`Unknown language: ${language} (en|de)`, `Unbekannte Sprache: ${language} (en|de)`));
  if (source !== undefined && !(sourceLanguages as readonly string[]).includes(source)) throw Error(both(`Unknown source language: ${source} (${sourceLanguages.join("|")})`, `Unbekannte Quellsprache: ${source} (${sourceLanguages.join("|")})`));
  if (!Number.isInteger(jobs) || jobs < 1 || jobs > 16) throw Error(both("--concurrency takes an integer from 1 to 16", "--concurrency nimmt eine ganze Zahl von 1 bis 16"));
  if ((operation === "plan" || operation === "run" || operation === "emit") && source === undefined) throw Error(both(`units ${operation} needs --for=go|python`, `units ${operation} braucht --for=go|python`));
  if (operation === "emit" && one("--out") === undefined) throw Error(both("units emit needs --out=<directory>", "units emit braucht --out=<Verzeichnis>"));
  if (operation === "exec" && (one("--spec") === undefined || (one("--out") === undefined && one("--out-root") === undefined))) throw Error(both("units exec needs --spec=<file> and --out=<file> or --out-root=<directory>", "units exec braucht --spec=<Datei> und --out=<Datei> oder --out-root=<Verzeichnis>"));
  return Object.freeze({
    operation, target, for: source as SourceLanguage | undefined, root: one("--root"), out: one("--out"), outRoot: one("--out-root"), spec: one("--spec"), iface: one("--iface"), ifaceDeps: values.get("--iface-dep") ?? [], implDeps: values.get("--impl-dep") ?? [],
    jobs, only: values.get("--only") ?? [], store: one("--receipts"), file: one("--file"), json: flags.has("--json"), language: language as "en" | "de" | undefined,
  });
}

/** 🎛️ Everything the command needs from the host process, so the command itself is testable without a build CLI: output, progress and cancellation of the surrounding invocation, a process runner, the tracked file inventory and (for the repository's canonical Go layout) the compiler overlay of the Go modules. */
export type UnitsCommandPortsV1 = Readonly<{
  write(line: string): void;
  progress(stage: string): Promise<void>;
  check(): void;
  signal: AbortSignal;
  language(requested: "en" | "de" | undefined): "en" | "de";
  run(argv: readonly string[], options: {readonly cwd: string; readonly env: Readonly<Record<string, string>>; readonly signal: AbortSignal}): Promise<{readonly code: number; readonly output: string}>;
  cppProject?(root: string): Promise<CppProjectV1>;
  planNative?(root: string, files: readonly string[], context: NativePlanContextV1, bazelLanguage?:"en"|"de"): Promise<NativeUnitPlanV1 | undefined>;
  layers?(root: string, edges: readonly (readonly number[])[]): Promise<readonly number[] | undefined>;
  files(root: string, signal: AbortSignal, patterns: readonly string[], language: SourceLanguage): Promise<readonly string[]>;
  goOverlay?(root: string, modules: readonly string[]): Promise<Readonly<{replace: Readonly<Record<string, string>>; excludedDirectories: readonly string[]}>>;
  goLayout?():Promise<CanonicalGoLayout|undefined>;
}>;

const textOf = (path: string): string => readFileSync(path, "utf8");
const writeText = (path: string, text: string): void => {mkdirSync(dirname(path), {recursive: true}); writeFileSync(path, text);};
const absolute = (root: string, path: string): string => isAbsolute(path) ? path : resolve(root, path);
type Planned = {readonly graph: UnitGraphV1; readonly overlay: Readonly<Record<string, string>> | undefined; readonly files: readonly string[]; readonly modules: readonly PythonModuleV1[]; readonly native?:NativeUnitPlanV1};
async function sourceFiles(language: SourceLanguage, root: string, ports: UnitsCommandPortsV1): Promise<readonly string[]> {
  const selector = policy.sources[language];
  const patterns = [
    ...selector.names.map(name => ":(glob)**/" + name),
    ...selector.suffixes.map(suffix => ":(glob)**/*" + suffix),
    ...selector.foldedSuffixes.map(suffix => ":(icase,glob)**/*" + suffix),
  ];
  const tracked = (await ports.files(root, ports.signal, patterns, language)).filter(path => matchesUnitSourceV1(language, path.slice(path.lastIndexOf("/") + 1)));
  ports.check();
  return tracked;
}
async function planFor(language: SourceLanguage, root: string, tracked: readonly string[], ports: UnitsCommandPortsV1, context: NativePlanContextV1 | undefined, nativePlan:boolean,bazelLanguage?:"en"|"de"): Promise<Planned> {
  const cache = new Map<string, string>(), read = (path: string): string => {let text = cache.get(path); if (text === undefined) {text = textOf(join(root, path)); cache.set(path, text);} return text;};
  if (language === "python") {
    const planned = planPythonUnitsV1({files: tracked, read}, {policy, roots: [""], toolchain: context?.language === "python" ? context.toolchain : "python3", pins: {}});
    return {graph: planned.graph, overlay: undefined, files: tracked, modules: planned.modules};
  }
  if (language === "dotnet") return {graph: planDotnetUnitsV1({files: tracked, read}, {policy, toolchain: context && "toolchain" in context ? context.toolchain : ""}).graph, overlay: undefined, files: tracked, modules: []};
  if (language === "wit") return {graph: planWitUnitsV1({files: tracked, read}, {policy, toolchain: "owned wit parser v1"}).graph, overlay: undefined, files: tracked, modules: []};
  if (language === "tex") return {graph: planTexUnitsV1({files: tracked, read}, {policy, toolchain: context && "toolchain" in context ? context.toolchain : ""}), overlay: undefined, files: tracked, modules: []};
  if (context?.language === "cpp") return {graph: planCppUnitsV1(context.project, {files: tracked, read}, {policy}), overlay: undefined, files: tracked, modules: []};
  const [os, arch, cgo] = (await ports.run(["go", "env", "GOOS", "GOARCH", "CGO_ENABLED"], {cwd: root, env: {}, signal: ports.signal})).output.trim().split("\n"), version = (await ports.run(["go", "version"], {cwd: root, env: {}, signal: ports.signal})).output.trim();
  const goContext: GoBuildContextV1 = {goos: os!, goarch: arch!, goMinor: Number(/go1\.(\d+)/.exec(version)?.[1] ?? 25), cgo: cgo === "1", tags: []};
  if(nativePlan && ports.planNative){
    const layout=await ports.goLayout?.();
    if(layout){
      const native=await ports.planNative(root,tracked,{language:"go",toolchain:version,context:goContext,layout},bazelLanguage);
      if(native)return {graph:native.graph,overlay:undefined,files:tracked,modules:[],native};
    }
  }
  const moduleDirs = tracked.filter(path => path === "go.mod" || path.endsWith("/go.mod")).map(path => path.includes("/") ? path.slice(0, path.lastIndexOf("/")) : "");
  const given = ports.goOverlay ? await profilePhaseV1("units.go-overlay.retained",()=>ports.goOverlay!(root,moduleDirs.map(dir=>join(root,dir)))) : undefined;
  const overlay = given?.replace;
  const inventory=given?goOverlayInventoryV1(tracked,root,given.replace,given.excludedDirectories):undefined;
  const realPath=(path:string):string=>inventory?.replacements.get(path)??path;
  const snapshot:GoWorkspaceSnapshotV1={files:inventory?.files??tracked,read:path=>read(realPath(path)),realPath};
  ports.check();
  if(nativePlan && ports.planNative){
    const native=await ports.planNative(root,snapshot.files,{language:"go",toolchain:version,context:goContext,replacements:[...inventory?.replacements??[]]},bazelLanguage);
    if(native)return {graph:native.graph,overlay,files:tracked,modules:[],native};
  }
  const planned = planGoUnitsV1(snapshot, {policy, context: goContext, toolchain: version, tests: true});
  return {graph: planned.graph, overlay, files: tracked, modules: []};
}

/** 🛠️ Configures the checkout with CMake and Ninja into a scratch directory and reads the file API reply (`codemodel-v2` and the target files) into the C/C++ planner's model. */
export async function cmakeProjectV1(root: string, ports: Pick<UnitsCommandPortsV1, "run" | "signal">, tools?: Readonly<{cmake:string;ninja:string}>): Promise<CppProjectV1> {
  const scratch = mkdtempSync(join(tmpdir(), "units-cmake-"));
  try {
    writeText(join(scratch, ".cmake/api/v1/query/codemodel-v2"), "");
    if (process.platform === "win32") writeText(join(scratch,".cmake/api/v1/query/toolchains-v1"), "");
    const configured = await ports.run([tools?.cmake ?? "cmake", "-S", root, "-B", scratch, "-G", "Ninja", ...(tools ? [`-DCMAKE_MAKE_PROGRAM=${tools.ninja}`] : [])], {cwd: root, env: {}, signal: ports.signal});
    if (configured.code !== 0) throw Error(both(`cmake configure failed:\n${configured.output.trim()}`, `cmake-Konfiguration fehlgeschlagen:\n${configured.output.trim()}`));
    const replyDirectory = join(scratch, ".cmake/api/v1/reply"), fs = await import("node:fs"), index = fs.readdirSync(replyDirectory).filter(name => name.startsWith("index-")).sort().at(-1)!;
    const reply = JSON.parse(textOf(join(replyDirectory, index))) as {objects: {kind: string; jsonFile: string}[]}, codemodel = JSON.parse(textOf(join(replyDirectory, reply.objects.find(row => row.kind === "codemodel")!.jsonFile))) as {configurations: {targets?: {jsonFile: string}[]}[]};
    const targets = (codemodel.configurations[0]!.targets ?? []).map(row => JSON.parse(textOf(join(replyDirectory, row.jsonFile))));
    const cache = textOf(join(scratch, "CMakeCache.txt")), entry = (name: string): string => new RegExp(`^${name}:[A-Z]+=(.*)$`, "m").exec(cache)?.[1] ?? "";
    const compilerBase = (path: string): string => path.replaceAll("\\", "/").split("/").at(-1) ?? "";
    const cxx = compilerBase(entry("CMAKE_CXX_COMPILER")) || "c++", c = compilerBase(entry("CMAKE_C_COMPILER")) || "cc";
    const toolchains = reply.objects.find(row => row.kind === "toolchains");
    const compiler = toolchains && (JSON.parse(textOf(join(replyDirectory,toolchains.jsonFile))) as {toolchains: {language:string;compiler:{id?:string;version?:string}}[]}).toolchains.find(row => row.language === "CXX")?.compiler;
    const version = compiler?.id && compiler.version ? `${compiler.id} ${compiler.version}` :
      (await ports.run([cxx, "--version"], {cwd: root, env: {}, signal: ports.signal})).output.split("\n")[0]!.trim();
    return cmakeReplyToCppProjectV1({codemodel, targets}, root, {c, cxx, version});
  } finally {rmSync(scratch, {recursive: true, force: true});}
}

/** 🔎️ Reads the dependency files of an `exec` into facts the key and the executor need. */
function dependencyFacts(unit: UnitV1, parsed: UnitsArgumentsV1, root: string): {facts: Map<string, UnitResultFactsV1>; artifacts: Map<string, string | null>} {
  const interfaces = new Map<string, {closure: string; artifact: string | null}>(), outputs = new Map<string, string>();
  const read = (path: string, name: "InterfaceFile" | "OutFile"): Record<string, any> => {
    const value = JSON.parse(textOf(absolute(root, path))) as Record<string, any>, failures = unitsSchemaFailuresV1(name, value);
    if (failures.length) throw Error(both(`Not a unit ${name} file: ${path} (${failures[0]})`, `Keine ${name}-Datei einer Einheit: ${path} (${failures[0]})`));
    if(name==="OutFile"&&!value.ok)throw Error(both(`Failed dependency: ${value.unit}`, `Fehlgeschlagene Abhängigkeit: ${value.unit}`));
    return value;
  };
  if (parsed.outRoot) {
    for (const dependency of unit.dependencies) {
      const name = unitTargetNameV1(dependency.unit);
      if (dependency.use === "interface" || dependency.use === "both") {const file = read(join(parsed.outRoot, name, "iface.json"), "InterfaceFile"); if(file.unit!==dependency.unit)throw Error(both(`Incorrect dependency receipt: ${file.unit}`, `Falscher Abhängigkeitsbeleg: ${file.unit}`)); interfaces.set(dependency.unit, {closure: file.closure, artifact: file.artifact});}
      if (dependency.use === "implementation" || dependency.use === "both") {const file = read(join(parsed.outRoot, name, "out.json"), "OutFile"); if(file.unit!==dependency.unit)throw Error(both(`Incorrect dependency receipt: ${file.unit}`, `Falscher Abhängigkeitsbeleg: ${file.unit}`)); outputs.set(dependency.unit,file.closure);}
    }
  } else {
    for (const path of parsed.ifaceDeps) {const file = read(path, "InterfaceFile"); interfaces.set(file.unit, {closure: file.closure, artifact: file.artifact});}
    for (const path of parsed.implDeps) {const file = read(path, "OutFile"); outputs.set(file.unit, file.closure);}
  }
  const facts = new Map<string, UnitResultFactsV1>(), artifacts = new Map<string, string | null>();
  for (const dependency of unit.dependencies) {
    if (dependency.use === "declared") continue;
    const face = interfaces.get(dependency.unit), out = outputs.get(dependency.unit);
    if ((dependency.use === "interface" || dependency.use === "both") && !face) throw Error(both(`Missing interface file of ${dependency.unit}`, `Schnittstellendatei von ${dependency.unit} fehlt`));
    if ((dependency.use === "implementation" || dependency.use === "both") && out === undefined) throw Error(both(`Missing result file of ${dependency.unit}`, `Ergebnisdatei von ${dependency.unit} fehlt`));
    facts.set(dependency.unit, {interfaceClosure: face?.closure ?? null, outputClosure: out ?? ""});
    if (face) artifacts.set(dependency.unit, face.artifact);
  }
  return {facts, artifacts};
}

/** 🏭️ Runs the executor of a unit's language. Hermetic build tools run it inside the sandbox: only the unit's files and the published files of its dependencies exist. */
function executorFor(unit: UnitV1, root: string, scratch: string, ports: UnitsCommandPortsV1, overlay?: string, modules: readonly PythonModuleV1[] = []): (request: ExecuteRequestV1) => Promise<ExecuteOutcomeV1> {
  const read = (path: string): string => textOf(join(root, path));
  if (unit.language === "go") return goUnitExecutorV1({workspace: root, outputRoot: scratch, run: ports.run, ...(overlay ? {overlay} : {})});
  if (unit.language === "python") return pythonUnitExecutorV1({workspace: root, outputRoot: scratch, policy, modules, read, run: ports.run});
  if (unit.language === "dotnet") return dotnetUnitExecutorV1({workspace: root, outputRoot: scratch, run: ports.run});
  if (unit.language === "cpp") return cppUnitExecutorV1({workspace: root, outputRoot: scratch, run: ports.run, platform: process.platform});
  if (unit.language === "wit") return witUnitExecutorV1({workspace: root, read});
  if (unit.language === "tex") return texUnitExecutorV1({workspace: root, outputRoot: scratch, run: ports.run});
  throw Error(both(`No units executor for ${unit.language}: the ${unit.language} units run through their own engine`, `Kein Units-Ausführer für ${unit.language}: Die ${unit.language}-Einheiten laufen über ihre eigene Engine`));
}

/** 🚀️ Runs `repo units`: plans the Go or Python units of the checkout, runs them with the early-cutoff engine, emits the Nx targets or the Bazel build files for them, or executes one unit (the action both build tools run). Progress is published per stage and unit, every stage checks for cancellation. */
export async function runUnitsCommandV1(live: string, args: readonly string[], ports: UnitsCommandPortsV1): Promise<void> {
  const parsed = unitsArgumentsV1(args.slice(args[0] === "units" ? 1 : 0)), lang = ports.language(parsed.language), root = parsed.root ? absolute(live, parsed.root) : live;
  const say = (name: Parameters<typeof unitsMessageV1>[2], values: Record<string, string | number> = {}): string => unitsMessageV1(policy, lang, name, values);
  if (parsed.operation === "exec") {
    ports.check();
    const unit = JSON.parse(textOf(absolute(live, parsed.spec!))) as UnitV1, failures = unitsSchemaFailuresV1("Unit", unit);
    if (failures.length) throw Error(both(`Not a unit spec: ${parsed.spec} (${failures[0]})`, `Keine Einheitenbeschreibung: ${parsed.spec} (${failures[0]})`));
    await ports.progress(`exec:${unit.id}`);
    const {facts, artifacts} = dependencyFacts(unit, parsed, live), scratch = mkdtempSync(join(tmpdir(), "unit-exec-"));
    try {
      const key = unitKeyV1(unit, {digest: path => {try {return sha256V1(readFileSync(join(root, path)));} catch {return "absent";}}, dependencies: facts});
      const outcome = await executorFor(unit, root, scratch, ports)({
        unit, key, signal: ports.signal,
        dependencies: unit.dependencies.map(dependency => ({unit: dependency.unit, use: dependency.use, interfaceClosure: facts.get(dependency.unit)?.interfaceClosure ?? null, outputClosure: facts.get(dependency.unit)?.outputClosure ?? "", artifact: artifacts.get(dependency.unit) ?? null})),
      });
      ports.check();
      const outFile = parsed.outRoot ? join(parsed.outRoot, unitTargetNameV1(unit.id), "out.json") : parsed.out!, ifaceFile = parsed.outRoot ? join(parsed.outRoot, unitTargetNameV1(unit.id), "iface.json") : parsed.iface;
      const closure = sha256V1(canonicalJsonV1({o: outcome.outputs, d: unit.dependencies.filter(dependency => dependency.use === "implementation" || dependency.use === "both").map(dependency => [dependency.unit, facts.get(dependency.unit)!.outputClosure]).sort((a, b) => compareCodePointsV1(a[0]!, b[0]!))}));
      writeText(absolute(live, outFile), JSON.stringify({version: 1, unit: unit.id, key, ok: outcome.ok, diagnostics: outcome.diagnostics, outputs: outcome.outputs, closure}) + "\n");
      if (unit.interface && ifaceFile && outcome.interface !== null) {
        const own = interfaceClosureV1(unit, outcome.interface, facts, policy, outcome.exposes ?? null)!;
        writeText(absolute(live, ifaceFile), JSON.stringify(unitInterfaceFileV1(unit, outcome.interface, own, outcome.artifact ?? null)) + "\n");
      }
      ports.write(outcome.ok ? say("ran", {unit: unit.id, milliseconds: outcome.milliseconds ?? 0}) : say("failed", {unit: unit.id}) + (outcome.diagnostics ? "\n" + outcome.diagnostics : ""));
      if (!outcome.ok) throw Error(say("failed", {unit: unit.id}));
    } finally {rmSync(scratch, {recursive: true, force: true});}
    return;
  }
  await ports.progress("plan");
  ports.check();
  const publishPlan = (graph: UnitGraphV1, stats: {units:number;edges:number;layers:number}): void => {
    if (parsed.file) writeText(absolute(live,parsed.file),JSON.stringify(graph));
    ports.write(parsed.json?JSON.stringify(graph,null,2):say("planning",stats));
  };
  const files = await sourceFiles(parsed.for!,root,ports);
  const context:NativePlanContextV1|undefined=parsed.for==="wit"?{language:"wit"}
    :parsed.for==="tex"?{language:"tex",toolchain:`Tectonic ${tectonicToolchain.version}`}
    :parsed.for==="dotnet"?{language:"dotnet",toolchain:`dotnet ${(await ports.run(["dotnet","--version"],{cwd:root,env:{},signal:ports.signal})).output.trim()}`}
    :parsed.for==="python"?{language:"python",toolchain:(await ports.run(["python3","--version"],{cwd:root,env:{},signal:ports.signal})).output.trim()||"python3"}
    :parsed.for==="cpp"?{language:"cpp",project:await (ports.cppProject?.(root) ?? cmakeProjectV1(root,ports))}
    :undefined;
  const nativePlan=parsed.operation==="plan"||parsed.operation==="emit",bazelLanguage=parsed.target==="bazel"?lang:undefined;
  const native=context&&nativePlan?await ports.planNative?.(root,files,context,bazelLanguage):undefined;
  const planned:Planned=native?{graph:native.graph,native,files,overlay:undefined,modules:[]}
    :await planFor(parsed.for!,root,files,ports,context,nativePlan,bazelLanguage);
  if(planned.native && parsed.operation==="plan"){
    ports.check();
    publishPlan(planned.graph,planned.native);
    return;
  }
  const graph=planned.native?planned.graph:readUnitGraphV1(planned.graph,policy);
  const plan=!planned.native&&ports.layers?await projectUnitPlanV1(graph,edges=>ports.layers!(root,edges)):planUnitsV1(graph);
  if (parsed.operation === "plan") {
    const edges = graph.units.reduce((total, unit) => total + unit.dependencies.length, 0);
    const last = plan.order.at(-1), layers = last === undefined ? 0 : plan.layer[last]! + 1;
    publishPlan(graph,{units:graph.units.length,edges,layers});
    return;
  }
  if (parsed.operation === "emit") {
    const out = absolute(live, parsed.out!), specRoot = parsed.target === "nx" ? NX_EMISSION_V1.specRoot : "specs";
    await ports.progress("emit");
    ports.check();
    for (const [path, text] of Object.entries(unitSpecsV1(plan, specRoot))) {
      ports.check();
      writeText(join(out, path), text);
    }
    if (parsed.target === "nx") writeText(join(out, NX_EMISSION_V1.document), JSON.stringify(nxUnitTargetsV1(plan, {outputRoot: NX_EMISSION_V1.outputRoot, specRoot, command: NX_EMISSION_V1.launcher}), null, 2) + "\n");
    else {
      const tracked = new Set(planned.files);
      const extraInputs = (unit: UnitV1): readonly string[] => {
        if (unit.language !== "go") return [];
        const source = unit.sources[0] ?? "";
        for (let directory = source.includes("/") ? source.slice(0, source.lastIndexOf("/")) : ""; ; directory = directory.slice(0, Math.max(0, directory.lastIndexOf("/")))) {
          const mod = directory === "" ? "go.mod" : `${directory}/go.mod`;
          if (tracked.has(mod)) return [mod, ...(tracked.has(mod.replace(/go\.mod$/, "go.sum")) ? [mod.replace(/go\.mod$/, "go.sum")] : [])];
          if (directory === "") return [];
        }
      };
      writeText(join(out, "units.bzl"), UNITS_BZL_V1);
      const build=planned.native?.bazel ?? profilePhaseV1("units.bazel-emit.retained",()=>
        bazelUnitsV1(plan,{runner:"//:runner",load:"//:units.bzl",specRoot,policy,extraInputs,environment:{SEMIO_LANGUAGE:lang}}));
      ports.check();
      writeText(join(out, "BUILD.bazel"), build);
    }
    ports.write(`${say("done", {ran: plan.order.length, hit: 0, cutoff: 0, failed: 0})}: ${out}`);
    return;
  }
  const store = parsed.store ? fileUnitsStoreV1(absolute(live, parsed.store)) : memoryUnitsStoreV1();
  const scratch = mkdtempSync(join(tmpdir(), "units-run-"));
  let overlayFile: string | undefined;
  if (planned.overlay) {overlayFile = join(scratch, "overlay.json"); writeText(overlayFile, JSON.stringify({Replace: planned.overlay}));}
  try {
    const executors = new Map<string, (request: ExecuteRequestV1) => Promise<ExecuteOutcomeV1>>();
    const host = {
      digest: (path: string): string => {try {return sha256V1(readFileSync(join(root, path)));} catch {return "absent";}},
      execute: (request: ExecuteRequestV1): Promise<ExecuteOutcomeV1> => {
        let executor = executors.get(request.unit.language);
        if (!executor) {executor = executorFor(request.unit, root, scratch, ports, overlayFile, planned.modules); executors.set(request.unit.language, executor);}
        return executor(request);
      },
    };
    const result: UnitsRunResultV1 = await runUnitsV1(plan, policy, host, store, {
      concurrency: parsed.jobs, signal: ports.signal, ...(parsed.only.length ? {only: parsed.only} : {}),
      onProgress: row => {void ports.progress(`${row.status}:${row.unit}`); if (!parsed.json) ports.write(say(row.status === "hit" ? "hit" : row.status === "failed" ? "failed" : row.status === "blocked" ? "blocked" : row.cutoff ? "cutoff" : "ran", {unit: row.unit, milliseconds: row.milliseconds, dependency: ""}));},
    });
    if (parsed.file) writeText(absolute(live, parsed.file), JSON.stringify(result, null, 2));
    ports.write(parsed.json ? JSON.stringify(result, null, 2) : say("done", {ran: result.ran, hit: result.hit, cutoff: result.cutoff, failed: result.failed}));
    if (result.cancelled) throw Error(say("cancelled"));
    if (result.failed || result.blocked) throw Error(both(`${result.failed} units failed, ${result.blocked} blocked`, `${result.failed} Einheiten fehlgeschlagen, ${result.blocked} blockiert`));
  } finally {rmSync(scratch, {recursive: true, force: true});}
}

/** 🏗️ Binds the command to the running build CLI: its invocation for progress and cancellation, its owned process execution and (Go) the repository's canonical compiler overlay. */
export async function unitsCommandPortsV1(root: string, invocation: import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts").ScriptInvocation): Promise<UnitsCommandPortsV1> {
  const routing = await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"), execution = await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts"), language = await import("../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts");
  return Object.freeze({
    write: writeResultLineV1,
    progress: (stage: string) => routing.advanceScriptInvocation(invocation, "units:" + stage, "running"),
    check: () => routing.checkScriptInvocation(invocation),
    signal: invocation.control.signal,
    language: (requested: "en" | "de" | undefined) => requested ?? language.resolveLanguageV1(["en", "de"], [], process.env).language as "en" | "de",
    run: async (argv, options) => {
      try {
        const env = {...process.env, ...options.env};
        const [alias, ...arguments_] = argv;
        if (alias === "tectonic" || alias === "python3" || alias === "dotnet") {
          const {createToolAdmissionV1,findToolV1,resolveRegisteredToolV1,runToolV1} = await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts");
          const {BUILD_HOST_CAPACITY_POLICY_V1} = await import("../../🌡️host-capacity/🟦️.ts");
          const {default: capture} = await import("../../🧰️tool-registry/⌨️command/📥️capture/🔣️.json");
          const registered = {root, cwd: options.cwd, env, signal: options.signal, capture: true, check: false,
            maxBuffer: capture.definitions.Limits.const.maximumStreamBytes, timeout: capture.definitions.Limits.const.executionMilliseconds,
            admission: createToolAdmissionV1(BUILD_HOST_CAPACITY_POLICY_V1, {environment: env})};
          if (alias === "dotnet") {
            const result = await runDotnetUnitToolV1(arguments_, registered);
            return {code: result.status === 0 ? 0 : 1, output: result.stdout + result.stderr};
          }
          if (alias === "python3") {
            const result = await runToolV1("python", arguments_, {...registered, command: alias, caller: import.meta.url});
            return {code: result.status === 0 ? 0 : 1, output: result.stdout + result.stderr};
          }
          const compiler = resolveRegisteredToolV1(findToolV1("tectonic")!, root, {env});
          if (!compiler.pin.version) throw refuseBuildV1("invalid","units.pinned-tex-compiler-required");
          const result = await runToolV1("tectonic", arguments_, {...registered, caller: import.meta.url, expectedProbe: "Tectonic " + compiler.pin.version});
          return {code: result.status ?? 1, output: result.stdout + result.stderr};
        }
        return {code: 0, output: await execution.captureOwnedCommandV1(argv[0]!, argv.slice(1), options.cwd, {env, signal: options.signal})};
      } catch (error) {
        options.signal.throwIfAborted();
        return {code: 1, output: String(error instanceof Error ? error.message : error)};
      }
    },
    files: (directory, signal, patterns, source) => unitSourcesV1(directory, signal, patterns, source, invocation),
    cppProject: async (root: string) => {
      const {withUnitCmakeV1} = await import("../../🛠️cmake/📋️units/🟦️.ts");
      return withUnitCmakeV1(invocation, tools => cmakeProjectV1(root,{signal:invocation.control.signal,run:async (argv,{cwd}) => {
        try {return {code:0,output:await tools.run(argv[0]!,argv.slice(1),cwd)};} catch (error) {invocation.control.signal.throwIfAborted();return {code:1,output:String(error instanceof Error ? error.message : error)};}
      }},tools));
    },
    planNative: async (directory: string, files: readonly string[], context: NativePlanContextV1, bazelLanguage?:"en"|"de") => {
      const {nativeUnitPlanV1} = await import("./🚏️plan/🟦️.ts");
      const planned = await nativeUnitPlanV1(directory,files,context,invocation,bazelLanguage);
      if (planned) await routing.advanceScriptInvocation(invocation, `units:native-${context.language}-plan`, "running");
      return planned;
    },
    layers: async (directory: string, edges: readonly (readonly number[])[]) => {
      const {nativeUnitLayersV1} = await import("../../🕸️graph/🔍️projection/📡️worker/🟦️.ts");
      const layers = await nativeUnitLayersV1(directory, edges, invocation);
      if (layers) await routing.advanceScriptInvocation(invocation, "units:native-layers", "running");
      return layers;
    },
    goOverlay: canonicalGoOverlayV1,
    goLayout: async ()=>{
      const {nativeGoUnitLayoutV1}=await import("./🚏️plan/🟦️.ts");
      return nativeGoUnitLayoutV1();
    },
  });
}

/** 🧩️ The compiler overlay of the repository's canonical Go layout for the given module roots, from the library planner that `go-all` uses (member directories become sources, case leaves become tests of their parent package), and the directory names the layout keeps out of the compiler. */
export async function canonicalGoOverlayV1(root: string, modules: readonly string[]): Promise<Readonly<{replace: Readonly<Record<string, string>>; excludedDirectories: readonly string[]}>> {
  const {canonicalGoPlan} = await import("../../../🧪️testing/🐹️go-plan/🟦️.ts");
  const {readCanonicalGoLayoutV1} = await import("../../../🔍️discovery/🐹️go-layout/🟦️.ts");
  const layout = readCanonicalGoLayoutV1(), replace: Record<string, string> = {};
  for (const module of modules) {
    if (!module.startsWith(root)) continue;
    for (const [virtual, source] of Object.entries(canonicalGoPlan(module).replacements)) {
      if (replace[virtual] !== undefined && replace[virtual] !== source) throw Error(both(`Go input overlay collision: ${virtual}`, `Kollision im Go-Eingabe-Overlay: ${virtual}`));
      replace[virtual] = source;
    }
  }
  return {replace, excludedDirectories: [layout.testsDirectory, ...layout.sourceDirectoryNames, ...layout.opaqueDirectoryNames]};
}

/** 🚪️ The entry the build CLI calls for `repo units`. */
export async function runUnitsCliV1(root: string, args: readonly string[], invocation: import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts").ScriptInvocation): Promise<void> {
  await runUnitsCommandV1(root, args, await unitsCommandPortsV1(root,invocation));
}
