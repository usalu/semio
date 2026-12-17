import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import ts from "typescript";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, posix, resolve } from "node:path";
import { pythonEnvironmentInterpreterV1, pythonEnvironmentMissingV1, pythonEnvironmentOfProjectV1 } from "../../../../../../../🔨️modules/🏃️process/🏗️build/🧰️toolchains/🟦️.ts";
import { createScriptProcessEnvelope, Script, ScriptRouter, withScriptProcessEnvelope, type ScriptInvocation } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { diskZeroTouchTreeV1, scanModuleSpecifiersV1 } from "../../../🏗️build/📥️source/🛗️zero-touch/🟦️.ts";
import { readRootCommandHelpRequestV1, readRootCommandRegistryV1, registerRootCommandsV1, renderRootCommandHelpV1, rootCommandHelpV1, rootCommandRegistryV1, rootCommandRequirementV1, type RootCommandRequiresV1, type RootCommandRouteV1, type RootCommandV1 } from "../🟦️.ts";
import { buildOwnedInvocationV1, dependencyGateV1, dependencyProvisionPortsV1, ensureRootDependenciesV1, provisionCommandLineV1, provisionEnvironmentV1, type DependencyProvisionPortsV1 } from "../🥾️provision/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import data from "../🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };
import stagedReadiness from "./staged-dependency-readiness.json" with { type: "json" };
import catalogue from "../../../🏗️build/⚙️operations/🔣️catalog.json" with { type: "json" };

const root = resolve(import.meta.dir, "../../../../../../../.."), registry = rootCommandRegistryV1();
type Patch = Readonly<{ op: "set" | "delete"; path: readonly (string | number)[]; value?: unknown }>;

const patched = (patches: readonly Patch[]): unknown => {
  const copy = structuredClone(data) as Record<string, any>;
  for (const patch of patches) {
    const parent = patch.path.slice(0, -1).reduce((value, key) => value[key], copy), key = patch.path.at(-1)!;
    if (patch.op === "delete") delete parent[key]; else parent[key] = patch.value;
  }
  return copy;
};

const exportedNames = (path: string, text: string): ReadonlySet<string> => {
  const source = ts.createSourceFile(path, text, ts.ScriptTarget.Latest, true), names = new Set<string>();
  for (const statement of source.statements) {
    if (ts.isExportDeclaration(statement) && statement.exportClause && ts.isNamedExports(statement.exportClause)) for (const element of statement.exportClause.elements) names.add(element.name.text);
    else if (ts.canHaveModifiers(statement) && ts.getModifiers(statement)?.some((modifier) => modifier.kind === ts.SyntaxKind.ExportKeyword)) {
      if (ts.isVariableStatement(statement)) for (const declaration of statement.declarationList.declarations) { if (ts.isIdentifier(declaration.name)) names.add(declaration.name.text); }
      else if ((ts.isClassDeclaration(statement) || ts.isFunctionDeclaration(statement)) && statement.name) names.add(statement.name.text);
    }
  }
  return names;
};

test("the registry satisfies its schema for the independent validator and for our reader", () => {
  const validate = new Ajv({ strict: true }).compile(schema);
  expect(validate(data), JSON.stringify(validate.errors)).toBe(true);
  expect(readRootCommandRegistryV1(data).commands.length).toBe(fixture.expectedIds.length);
});

test("the registry declares exactly the expected commands and the expected requirements", () => {
  expect(registry.commands.map((command) => command.id)).toEqual(fixture.expectedIds);
  for (const requires of ["none", "dependencies", "staged"] as const) expect(registry.commands.filter((command) => command.requires === requires).map((command) => command.id)).toEqual(fixture.expectedRequires[requires]);
  expect<unknown>(Object.fromEntries(registry.commands.filter((command) => command.routes !== undefined).map((command) => [command.id, command.routes!.map((route) => ({ segments: route.segments, requires: route.requires }))]))).toEqual(fixture.expectedRoutes);
});

const reasonOf = (reason: RootCommandRouteV1["reason"] = { en: "x", de: "x" }) => reason;

for (const row of fixture.routeRequirements) {
  test(`route requirement: ${row.name}`, () => {
    const command = { ...registry.commands.find((candidate) => candidate.id === "verify")!, requires: row.requires, routes: row.routes.map((route) => ({ ...route, reason: reasonOf() })) } as RootCommandV1;
    expect(rootCommandRequirementV1(command, row.segments)).toBe(row.expected as RootCommandRequiresV1);
  });
}

for (const row of fixture.invalidRegistries) {
  test(`an invalid registry is refused: ${row.name}`, () => {
    const value = patched(row.patch as readonly Patch[]);
    expect(() => readRootCommandRegistryV1(value)).toThrow();
    expect(new Ajv({ strict: true }).compile(schema)(value), "independent validator").toBe(!row.schema);
  });
}

test("every command module exists and exports its command class, as the system scan and the TypeScript compiler agree", () => {
  for (const command of registry.commands) {
    const path = join(root, command.module), text = readFileSync(path, "utf8");
    expect(existsSync(path), command.module).toBe(true);
    const scanned = new Bun.Transpiler({ loader: "ts" }).scan(text).exports;
    expect(scanned, `${command.id} scan`).toContain(command.export);
    expect(exportedNames(command.module, text).has(command.export), `${command.id} compiler`).toBe(true);
  }
});

test("the root script loads every registry module lazily and none eagerly", () => {
  const tree = diskZeroTouchTreeV1(root), entry = tree.read("📜️script.ts")!, rows = scanModuleSpecifiersV1("📜️script.ts", entry);
  const loads = (file: string, command: RootCommandV1): boolean => {
    if (file === command.module) return true;
    const text = tree.read(file);
    if (text === undefined) return false;
    const source = ts.createSourceFile(file, text, ts.ScriptTarget.Latest, true);
    return source.statements.some((statement) => {
      if (!ts.isExportDeclaration(statement) || statement.isTypeOnly || !statement.moduleSpecifier || !ts.isStringLiteral(statement.moduleSpecifier)) return false;
      const specifier = statement.moduleSpecifier.text;
      const clause = statement.exportClause;
      return specifier.startsWith(".") && posix.join(posix.dirname(file), specifier) === command.module
        && clause !== undefined && ts.isNamedExports(clause)
        && clause.elements.some((member) => !member.isTypeOnly && member.name.text === command.export && (member.propertyName ?? member.name).text === command.export);
    });
  };
  for (const command of registry.commands) {
    const imports = rows.filter((row) => row.specifier.startsWith(".") && loads(posix.normalize(row.specifier), command));
    expect(imports.some((row) => row.kind === "dynamic"), `${command.id} dynamic`).toBe(true);
    expect(imports.some((row) => row.kind === "static"), `${command.id} static`).toBe(false);
  }
});

for (const row of fixture.helpRequests) {
  test(`help request ${JSON.stringify(row.argv)}`, () => {
    expect(readRootCommandHelpRequestV1(row.argv) ?? null).toEqual(row.request);
  });
}

for (const row of fixture.languages) {
  test(`help language ${JSON.stringify(row.environment)} ${JSON.stringify(row.argv)}`, () => {
    const help = row.refusal === undefined ? rootCommandHelpV1(registry, [...row.argv, "--help"], row.environment, () => [])! : undefined;
    if (row.refusal !== undefined) return void expect(() => rootCommandHelpV1(registry, [...row.argv, "--help"], row.environment, () => [])).toThrow(row.refusal);
    expect(help!.split("\n")[0]).toBe(`repo ./📜️script.ts - ${registry.labels.tagline![row.language!]}`);
  });
}

test("help renders every command, its requirement and its summary in every declared language", () => {
  for (const language of registry.languages) {
    const top = renderRootCommandHelpV1(registry, undefined, language);
    expect(top.split("\n").at(-1)).toBe(registry.labels.legend![language]!);
    for (const command of registry.commands) {
      expect(top.includes(command.summary[language]!), `${language} ${command.id} summary`).toBe(true);
      const own = renderRootCommandHelpV1(registry, command.id, language);
      expect(own.split("\n")[0]).toBe(`${command.id} - ${command.summary[language]}`);
      const label = { none: "requiresNone", dependencies: "requiresDependencies", staged: "requiresStaged" } as const;
      expect(own.includes(`${registry.labels.requires![language]}: ${registry.labels[label[command.requires]]![language]}`), `${language} ${command.id} requirement`).toBe(true);
      for (const route of command.routes ?? []) expect(own.split("\n").includes(`  ${command.id} ${route.segments.join(" ")}: ${registry.labels[label[route.requires]]![language]}`), `${language} ${command.id} route ${route.segments.join(" ")}`).toBe(true);
      expect(top.split("\n").some((line) => line.startsWith(`  ${command.id}${command.requires === "none" ? " " : " *"}`)), `${language} ${command.id} marker`).toBe(true);
    }
  }
  expect(() => renderRootCommandHelpV1(registry, "nonexistent", "en")).toThrow("Unknown command: nonexistent");
});

const run = async <T>(capabilities: object, body: (invocation: ScriptInvocation) => Promise<T>): Promise<T> => withScriptProcessEnvelope(createScriptProcessEnvelope({ version: 1, owner: "root-command-gate-law", maximumElapsedMilliseconds: 30_000 }, capabilities, Date.now()), body);

test("the router runs the gate before it loads a command and the loaders must match the registry", async () => {
  const order: string[] = [], small = readRootCommandRegistryV1(patched([{ op: "set", path: ["commands"], value: data.commands.slice(0, 2) }]));
  class First extends Script { run(): void { order.push("run"); } }
  const loaders = { repo: async () => { order.push("load repo"); return First; }, dev: async () => First };
  const router = registerRootCommandsV1(new ScriptRouter(root, root), small, loaders, async (command) => { order.push(`gate ${command.id}`); });
  await run({}, async (invocation) => { await router.run(["repo"], invocation); });
  expect(order).toEqual(["gate repo", "load repo", "run"]);
  const seen: string[] = [], routed = registerRootCommandsV1(new ScriptRouter(root, root), small, loaders, async (command, segments) => { seen.push(`${command.id}:${segments.join(",")}`); });
  await run({}, async (invocation) => { await routed.run(["dev", "mcp", "stdio", "os"], invocation); });
  expect(seen).toEqual(["dev:mcp,stdio,os"]);
  expect(() => registerRootCommandsV1(new ScriptRouter(root, root), small, { repo: loaders.repo }, async () => {})).toThrow("registry.root-command-loaders-must-match-the-registry");
  expect(() => registerRootCommandsV1(new ScriptRouter(root, root), small, { ...loaders, extra: loaders.dev }, async () => {})).toThrow("registry.root-command-loaders-must-match-the-registry");
});

test("the provisioning environment is a fresh build CLI birth and keeps everything else", () => {
  const environment = provisionEnvironmentV1({ PATH: "/bin", SEMIO_SCRIPT_PROCESS_INVOCATION: "{}", SEMIO_SCRIPT_POLICY: "{}", SEMIO_SCRIPT_CAPABILITIES: "{}", SEMIO_LANGUAGE: "de" });
  expect(environment).toEqual({ PATH: "/bin", SEMIO_LANGUAGE: "de" });
});

test("only an invocation issued by the build CLI for this workspace counts as provisioned", async () => {
  await run({}, async (invocation) => expect(buildOwnedInvocationV1(root, invocation)).toBe(false));
  await run({ workspaceRoot: root }, async (invocation) => expect(buildOwnedInvocationV1(root, invocation)).toBe(true));
  await run({ repositoryRoot: root }, async (invocation) => expect(buildOwnedInvocationV1(root, invocation)).toBe(true));
  await run({ workspaceRoot: join(root, "elsewhere") }, async (invocation) => expect(buildOwnedInvocationV1(root, invocation)).toBe(false));
});

for (const row of fixture.gate) {
  test(`dependency gate: ${row.name}`, async () => {
    const calls: { command: string; args: readonly string[]; cwd: string; label: string; environment: Readonly<Record<string, string | undefined>> }[] = [], lines: string[] = [];
    let clock = 0;
    const ports: DependencyProvisionPortsV1 = {
      ...dependencyProvisionPortsV1, stamp: undefined,
      available: () => "available" in row && row.available !== undefined ? row.available : true,
      run: async (command, args, cwd, label, environment) => { calls.push({ command, args, cwd, label, environment }); clock += 2500; if ("fail" in row && row.fail) throw new Error("boom"); },
      write: (line) => { lines.push(line); },
      now: () => clock,
    };
    const environment = { PATH: "/bin", SEMIO_LANGUAGE: "en", SEMIO_SCRIPT_PROCESS_INVOCATION: "{}", ...("environment" in row ? row.environment : {}) };
    const command = { ...registry.commands.find((candidate) => candidate.id === "verify")!, requires: row.requires, routes: (("routes" in row ? row.routes : undefined) ?? []).map((route: { segments: string[]; requires: string }) => ({ ...route, reason: reasonOf() })) } as RootCommandV1;
    const capabilities = JSON.parse(JSON.stringify(row.capabilities).replaceAll("@root", root.replaceAll("\\", "\\\\")));
    const gate = dependencyGateV1(root, registry, environment, ports);
    const attempt = run(capabilities, (invocation) => gate(command, row.segments, invocation));
    if ("fail" in row && row.fail) {
      const error = await attempt.then(() => undefined, (failure: Error) => failure);
      for (const part of fixture.gateFailure) expect(error?.message.includes(part), part).toBe(true);
    } else await attempt;
    expect(calls.length).toBe(row.provisions ? 1 : 0);
    if (!row.provisions) return expect(lines).toEqual([]);
    expect(calls[0]!.command).toBe(process.execPath);
    expect(calls[0]!.args).toEqual(fixture.provisionCommandLine.map((part: string, index: number) => index === 0 ? join(root, part) : part));
    expect(calls[0]!.args).toEqual(provisionCommandLineV1(root));
    expect(calls[0]!.cwd).toBe(root);
    expect(calls[0]!.label).toBe("dependencies");
    expect(Object.keys(calls[0]!.environment)).toEqual(["PATH", "SEMIO_LANGUAGE"]);
    const language = "environment" in row ? "de" : "en", progress = fixture.gateProgress[language as "en" | "de"];
    expect(lines[0]!.includes(progress[0]!), lines[0]).toBe(true);
    if (!("fail" in row && row.fail)) { expect(lines[1]!.includes(progress[1]!), lines[1]).toBe(true); expect(lines[1]!.includes("2.5")).toBe(true); }
  });
}

test("dependency availability agrees with the TypeScript loader on accessible generation directories", () => {
  for (const workspace of [root, join(root, "🔣️.json")]) {
    expect(dependencyProvisionPortsV1.available(workspace)).toBe(ts.sys.directoryExists(join(workspace, "node_modules")) && !pythonEnvironmentMissingV1(workspace));
  }
});

test("dependencies without a synchronized Python environment are not available, with it they are", () => {
  const workspace = mkdtempSync(join(tmpdir(), "semio-gate-python-"));
  try {
    mkdirSync(join(workspace, "node_modules"));
    expect(dependencyProvisionPortsV1.available(workspace)).toBe(true);
    writeFileSync(join(workspace, "pyproject.toml"), "[project]\nname = \"a\"\n");
    writeFileSync(join(workspace, "uv.lock"), "version = 1\n");
    expect(dependencyProvisionPortsV1.available(workspace)).toBe(false);
    const interpreter = pythonEnvironmentInterpreterV1(pythonEnvironmentOfProjectV1(workspace, "workspace"));
    mkdirSync(dirname(interpreter), { recursive: true });
    writeFileSync(interpreter, "");
    expect(dependencyProvisionPortsV1.available(workspace)).toBe(true);
  } finally {
    rmSync(workspace, { recursive: true, force: true });
  }
});

test("the staged MCP route loads with JavaScript and lets its own stage provision Python", async () => {
  const command = registry.commands.find(row => row.id === "dev")!;
  const db = new Database(":memory:");
  const decide = db.query("SELECT CASE WHEN ?1 = 0 OR (?2 = 'dependencies' AND ?3 = 0) THEN 1 ELSE 0 END AS provision");
  try {
    for (const row of stagedReadiness) {
      const workspace = mkdtempSync(join(tmpdir(), "semio-staged-gate-"));
      try {
        writeFileSync(join(workspace, "pyproject.toml"), "[project]\nname = \"a\"\n");
        writeFileSync(join(workspace, "uv.lock"), "version = 1\n");
        if (row.javascript) mkdirSync(join(workspace, "node_modules"));
        if (row.python) {
          const interpreter = pythonEnvironmentInterpreterV1(pythonEnvironmentOfProjectV1(workspace, "workspace"));
          mkdirSync(dirname(interpreter), { recursive: true });
          writeFileSync(interpreter, "");
        }
        const launcherRegistry = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json";
        const launcher = join(workspace, launcherRegistry);
        mkdirSync(dirname(launcher), { recursive: true });
        writeFileSync(launcher, readFileSync(join(root, launcherRegistry)));
        let provisioning = 0;
        const ports = { ...dependencyProvisionPortsV1, stamp: undefined, write: () => {}, run: async () => { provisioning++; } };
        const gate = dependencyGateV1(workspace, registry, { SEMIO_LANGUAGE: "en" }, ports);
        const route = row.route === "staged" ? ["mcp", "stdio", "os"] : [];
        await run({ workspaceRoot: workspace }, invocation => gate(command, route, invocation));
        const independent = decide.get(Number(row.javascript), row.route, Number(row.python)) as { provision: number };
        expect(Boolean(independent.provision)).toBe(row.provisionBeforeLoad);
        expect(provisioning).toBe(Number(row.provisionBeforeLoad));
      } finally { rmSync(workspace, { recursive: true, force: true }); }
    }
  } finally { db.close(); }
});

test("disconnect preserves the staging signal reason while a provisioning child stops", async () => {
  const controller = new AbortController();
  const ports: DependencyProvisionPortsV1 = { ...dependencyProvisionPortsV1, stamp: undefined, write: () => {}, run: (command, _args, cwd, label, environment, signal) => {
    const pending = dependencyProvisionPortsV1.run(command, ["-e", "setInterval(() => {}, 1000)"], cwd, label, environment, signal);
    controller.abort(new Error("client EOF"));
    return pending;
  } };
  const failure = await ensureRootDependenciesV1(root, registry, "dev", controller.signal, { SEMIO_LANGUAGE: "en" }, ports).catch(error => error);
  expect(failure).toBe(controller.signal.reason);
});

test("an aborted invocation stops before anything is provisioned", async () => {
  const controller = new AbortController(), calls: string[] = [], ports: DependencyProvisionPortsV1 = { ...dependencyProvisionPortsV1, stamp: undefined, run: async () => { calls.push("run"); }, write: () => {}, now: () => 0 };
  const command = registry.commands.find((candidate) => candidate.id === "verify")!, gate = dependencyGateV1(root, registry, { SEMIO_LANGUAGE: "en" }, ports);
  const error = await run({}, async (invocation) => { controller.abort(); return gate(command, [], { ...invocation, control: { ...invocation.control, signal: controller.signal } }); }).then(() => undefined, (failure: Error) => failure);
  expect(error).toBeDefined();
  expect(calls).toEqual([]);
});

test("a dependent command without any language refuses before it provisions anything", async () => {
  const calls: string[] = [], ports: DependencyProvisionPortsV1 = { ...dependencyProvisionPortsV1, stamp: undefined, run: async () => { calls.push("run"); }, write: (line) => { calls.push(line); }, now: () => 0 };
  const command = { ...registry.commands.find((candidate) => candidate.id === "verify")!, requires: "dependencies" } as RootCommandV1;
  const gate = dependencyGateV1(root, registry, { PATH: "/bin" }, ports, () => []);
  const error = await run({}, (invocation) => gate(command, [], invocation)).then(() => undefined, (failure: Error) => failure);
  expect(error?.message).toContain("No language selected");
  expect(error?.message).toContain("Keine Sprache");
  expect(calls).toEqual([]);
});

test("the registry data points at its schema and every reason is written in every declared language", () => {
  expect(join(import.meta.dir, "..", data.$schema)).toBe(join(import.meta.dir, "..", "🧬️schema/🔣️.json"));
  expect(JSON.parse(readFileSync(join(import.meta.dir, "..", data.$schema), "utf8"))).toEqual(schema);
  for (const command of registry.commands) for (const language of registry.languages) expect(command.reason[language]?.length, `${command.id} ${language}`).toBeGreaterThan(8);
  for (const command of registry.commands) for (const route of command.routes ?? []) for (const language of registry.languages) expect(route.reason[language]?.length, `${command.id} ${route.segments.join(" ")} ${language}`).toBeGreaterThan(8);
});

test("the default provisioning ports keep stdout clean for the command that follows, such as an MCP stdio server", async () => {
  const written = { out: [] as string[], err: [] as string[] }, stdout = process.stdout.write.bind(process.stdout), stderr = process.stderr.write.bind(process.stderr), log = console.log, error = console.error;
  const capture = (target: string[]) => ((chunk: string | Uint8Array, ...rest: unknown[]) => { target.push(typeof chunk === "string" ? chunk : Buffer.from(chunk).toString("utf8")); for (const part of rest) if (typeof part === "function") part(); return true; }) as typeof process.stdout.write;
  process.stdout.write = capture(written.out); process.stderr.write = capture(written.err); console.log = (...values: unknown[]) => { written.out.push(values.join(" ")); }; console.error = (...values: unknown[]) => { written.err.push(values.join(" ")); };
  try {
    dependencyProvisionPortsV1.write("gate-line");
    await dependencyProvisionPortsV1.run(process.execPath, ["-e", "console.log('child-line')"], root, "dependencies", { PATH: process.env.PATH }, new AbortController().signal);
  } finally {
    process.stdout.write = stdout; process.stderr.write = stderr; console.log = log; console.error = error;
  }
  expect(written.out.join("")).toBe("");
  expect(written.err.join("")).toContain("gate-line");
  expect(written.err.join("")).toContain("[dependencies] child-line");
});

test("every repair command of the operations catalogue names a root command and a lane its module really handles", () => {
  const repairs = (catalogue as unknown as { repairs: { id: string; command: string }[] }).repairs;
  expect(repairs.length).toBeGreaterThan(0);
  for (const repair of repairs) {
    const [frontend, script, id, lane, ...rest] = repair.command.split(" ");
    expect([frontend, script]).toEqual(["repo", "./📜️script.ts"]);
    const command = registry.commands.find((candidate) => candidate.id === id);
    expect(command, repair.command).toBeDefined();
    const sources = ["🌳️root/🟦️.ts", "🧾️taxonomy-lanes/🟦️.ts", "🏁️gate-lanes/🟦️.ts", "🟦️.ts"].map((path) => join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/✅️verify", path)).filter(existsSync).map((path) => readFileSync(path, "utf8")).join("\n");
    expect(sources, repair.command).toContain(`segments[0] === "${lane}"`);
    for (const word of rest) expect(sources, repair.command).toContain(`segments[0] === "${word}"`);
  }
});

test("cross-process provisioning followers recheck the sealed stamp under one owner", async () => {
  const row=JSON.parse(readFileSync(join(import.meta.dir,"provision-flight.json"),"utf8"));
  const policy=JSON.parse(readFileSync(join(import.meta.dir,"../🥾️provision/🔣️.json"),"utf8"));
  const policySchema=JSON.parse(readFileSync(join(import.meta.dir,"../🥾️provision/🧬️schema/🔣️.json"),"utf8"));
  expect(new Ajv().validate(policySchema,policy)).toBe(true);
  let sealed:string|undefined, runs=0, tail=Promise.resolve();
  const flight=async (_root:string,signal:AbortSignal,body:()=>Promise<void>)=>{ const before=tail; let release!:()=>void; tail=new Promise<void>(resolve=>{release=resolve}); await before; try{signal.throwIfAborted();await body()}finally{release()} };
  const make=():DependencyProvisionPortsV1=>({...dependencyProvisionPortsV1,flight,write:()=>{},stamp:{key:()=>({key:row.sealed,source:row.source}),sealed:()=>sealed,seal:(_root,key)=>{sealed=key}},run:async()=>{runs++;await Promise.resolve()}});
  await Promise.all(Array.from({length:row.participants},()=>ensureRootDependenciesV1(root,registry,"dev",new AbortController().signal,{SEMIO_LANGUAGE:"en"},make())));
  expect(runs).toBe(row.expectedRuns);
});

test("provisioning never seals drift or failure", async () => {
  for(const scenario of ["drift","failure"] as const){
    let source="before", sealed=0;
    const ports:DependencyProvisionPortsV1={...dependencyProvisionPortsV1,write:()=>{},flight:async (_root,signal,body)=>{signal.throwIfAborted();await body()},stamp:{key:()=>({key:source,source}),sealed:()=>undefined,seal:()=>{sealed++}},run:async()=>{if(scenario==="failure")throw new Error("failed");source="after"}};
    const run=ensureRootDependenciesV1(root,registry,"dev",new AbortController().signal,{SEMIO_LANGUAGE:"en"},ports);
    if(scenario==="failure")await expect(run).rejects.toThrow();else await run;
    expect(sealed).toBe(0);
  }
});
