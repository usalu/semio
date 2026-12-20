import {resolve,dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import Ajv from "ajv";
import _ from "lodash";
import ts from "typescript";
import {readFileSync} from "node:fs";
import {runInNewContext} from "node:vm";
import runtimeNames from "./runtime-filenames.json" with {type:"json"};
import exactArguments from "./exact-arguments.json" with {type:"json"};
import cppTools from "./cpp-tools.json" with {type:"json"};
import packageRootCases from "./package-roots.json" with {type:"json"};
import wasmTools from "./wasm-tools.json" with {type:"json"};
import invocationCases from "./📣️invocations/🔣️.json" with {type:"json"};
import invocationSchema from "./📣️invocations/🧬️schema/🔣️.json" with {type:"json"};
import { describe, expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { TOOL_REGISTRY_V1, toolCommandNameV1 } from "../../📖️registry/🟦️.ts";
import { runToolV1, findToolV1, readToolDigestsV1, readToolSourceV1, resolveToolV1, toolDigestForHostV1, toolEnvironmentNameMatchesV1, toolEnvironmentV1, toolPointerV1, type ToolHostV1 } from "../../🟦️.ts";

const files = (table: Record<string, string>) => ({ read: (path: string) => table[path] });
test("capacity rules honor exact argument boundaries against SQLite",()=>{
 const source=ts.createSourceFile("run.ts",readFileSync(new URL("../../🏃️run/🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),nodes:ts.VariableDeclaration[]=[];const visit=(node:ts.Node)=>{if(ts.isVariableDeclaration(node))nodes.push(node);ts.forEachChild(node,visit);};visit(source);
 const expression=nodes.find(node=>node.name.getText(source)==="declaredCapacity")!.initializer!.getText(source),db=new Database(":memory:");
 try{for(const row of exactArguments){const rule={command:"rustc",argumentsPrefix:["--print","sysroot"],exactArguments:row.exact,operation:"query"},actual=runInNewContext(expression,{owner:{capacity:{rules:[rule]}},commandName:"rustc",commandArgs:row.args});const oracle=db.query("select json_extract(?1,'$[0]')='--print' and json_extract(?1,'$[1]')='sysroot' and (?2=0 or json_array_length(?1)=2) as matched").get(JSON.stringify(row.args),Number(row.exact)) as {matched:number};expect(Boolean(oracle.matched)).toBe(row.matched);expect(actual.operation==="query").toBe(row.matched);}}finally{db.close();}
});
const host = (overrides: Partial<Omit<ToolHostV1, "pins">> & { present?: string[]; pins?: Record<string, string> } = {}): ToolHostV1 => {
  const { present: names, pins: table, ...rest } = overrides, present = new Set(names ?? []);
  return { platform: "darwin", architecture: "arm64", environment: { PATH: "/bin:/usr/bin" }, root: "/repo", home: "/home/u", execPath: "/runtime/node", runtimeCommand: "node", isExecutable: path => present.has(path), exists: path => present.has(path), list: () => [], pins: files(table ?? {}), ...rest };
};
const BOOT = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🧬️schema/🔣️.json";
const bootstrap = JSON.stringify({ definitions: { Pins: { const: { assets: [
  { tool: "go", version: "1.26.9", platform: "darwin", arch: "arm64", url: "u", sha256: "a".repeat(64) },
  { tool: "go", version: "1.26.9", platform: "linux", arch: "x64", url: "u", sha256: "b".repeat(64) },
  { tool: "uv", version: "0.11.6", platform: "darwin", arch: "arm64", url: "u", sha256: "c".repeat(64) },
] } } } });

test("Windows registry locators read lowercase explicit aliases, PATH and PATHEXT", () => {
  const entry=findToolV1("go")!, directory="/registered", binary=join(directory,"go.custom");
  const windows=host({platform:"win32",environment:{semio_tool_go:"/explicit/go",path:directory,pAtHeXt:".CUSTOM"},present:["/explicit/go",binary]});
  expect(resolveToolV1(entry,windows)).toMatchObject({command:"/explicit/go",source:"environment"});
  expect(resolveToolV1(entry,{...windows,exists:()=>false})).toMatchObject({command:binary,source:"path"});
  expect(resolveToolV1(entry,{...windows,platform:"linux"}).command).toBeNull();
});

test("package locators expand wildcard roots lazily in portable byte order", () => {
  const nx = findToolV1("nx")!, registry = { ...TOOL_REGISTRY_V1, packageRoots: packageRootCases.packageRoots };
  const names = packageRootCases.publishedAfterFirst.map(path => path.split("/")[1]!);
  const roots = packageRootCases.expected.map(path => join("/repo", path, "nx", "dist/bin/nx.js"));
  const db = new Database(":memory:");
  try {
    const rows = db.query("select value from json_each(?) order by cast(value as blob)").all(JSON.stringify(packageRootCases.publishedAfterFirst));
    expect(rows).toEqual(packageRootCases.expected.slice(1).map(value => ({value})));
  } finally { db.close(); }
  const observed: string[] = [];
  const system = host({ list: path => { observed.push(path); return names; } });
  expect(resolveToolV1(nx, { ...system, exists: path => path === roots[0] }, registry).prefix).toContain(roots[0]);
  expect(observed).toEqual([]);
  expect(resolveToolV1(nx, system, registry).tried.filter(path => roots.includes(path))).toEqual(roots);
  expect(observed).toEqual([join("/repo", "store")]);
});

test("a wide wildcard inventory selects its first installation in portable order", () => {
  const row = packageRootCases.earlyMatch;
  const names = Array.from({length: row.installations}, (_, index) => String(index).padStart(row.nameWidth, "0")).reverse();
  const nx = findToolV1("nx")!;
  const expected = join("/repo", row.expectedFirst, "nx", "dist/bin/nx.js");
  const registry = {...TOOL_REGISTRY_V1, packageRoots: [row.pattern]};
  const resolved = resolveToolV1(nx, host({list: () => names, present: [expected]}), registry);
  expect(resolved.tried).toContain(expected);
  expect(resolved.tried).not.toContain(join("/repo", row.expectedLast, "nx", "dist/bin/nx.js"));
});

describe("tool pins", () => {
  test("follows JSON pointers with escapes and reads TOML keys, text files and filtered rows", () => {
    expect(toolPointerV1({ "a/b": { "c~d": [10, 20] } }, "/a~1b/c~0d/1")).toBe(20);
    const go = findToolV1("go")!, cargo = findToolV1("cargo")!;
    expect(readToolSourceV1(go.pin.version, "/repo", files({ ["/repo/" + BOOT]: bootstrap }))).toBe("1.26.9");
    expect(readToolSourceV1(cargo.pin.version, "/repo", files({ "/repo/rust-toolchain.toml": "[toolchain]\nprofile = \"minimal\"\nchannel = \"nightly-2026-07-20\"\n" }))).toBe("nightly-2026-07-20");
    expect(readToolSourceV1({ file: ".bazelversion", format: "text" }, "/repo", files({ "/repo/.bazelversion": "8.4.2\n" }))).toBe("8.4.2");
    expect(readToolSourceV1(go.pin.version, "/repo", files({}))).toBeNull();
  });
  test("joins a CMake version object and keeps only the rows of the filter", () => {
    expect(readToolSourceV1({ file: "p.json", format: "json", pointer: "/v" }, "/r", files({ "/r/p.json": JSON.stringify({ v: { major: 3, minor: 28, patch: 0 } }) }))).toBe("3.28.0");
    const rows = readToolDigestsV1(findToolV1("go")!.pin.digests, "/repo", files({ ["/repo/" + BOOT]: bootstrap }));
    expect(rows.map(row => row.platform + "-" + row.architecture)).toEqual(["darwin-arm64", "linux-x64"]);
    expect(toolDigestForHostV1({ state: "pinned", version: "1", minimum: null, digests: rows }, "linux", "x64")?.sha256).toBe("b".repeat(64));
    expect(toolDigestForHostV1({ state: "pinned", version: "1", minimum: null, digests: rows }, "win32", "x64")).toBeUndefined();
  });
  test("reads one host field such as darwin-arm64", () => {
    const rows = readToolDigestsV1({ file: "d.json", pointer: "/d", where: {}, host: "host", sha256: "sha", name: "archive" }, "/r", files({ "/r/d.json": JSON.stringify({ d: [{ host: "darwin-arm64", sha: "x", archive: "a" }, { host: "win32-x64", sha: "y", archive: "b" }] }) }));
    expect(rows.map(row => [row.platform, row.architecture])).toEqual([["darwin", "arm64"], ["win32", "x64"]]);
  });
});

describe("tool resolution", () => {
  const git = findToolV1("git")!, bun = findToolV1("bun")!, tsc = findToolV1("tsc")!, go = findToolV1("go")!, micromamba = findToolV1("micromamba")!;
  test("tries the environment override first, then PATH, then the extra directories", () => {
    expect(resolveToolV1(git, host({ present: ["/over/git"], environment: { PATH: "/bin", SEMIO_TOOL_GIT: "/over/git" } })).command).toBe("/over/git");
    expect(resolveToolV1(git, host({ present: ["/bin/git"] })).source).toBe("path");
    expect(resolveToolV1(git, host({ present: ["/opt/homebrew/bin/git"], environment: { PATH: "/bin" } })).command).toBe("/opt/homebrew/bin/git");
    const missing = resolveToolV1(git, host());
    expect(missing.command).toBeNull();
    expect(missing.source).toBe("missing");
    expect(missing.tried.length).toBeGreaterThan(1);
  });
  test("uses the running Bun as bun and the provisioned digest directory otherwise", () => {
    expect(resolveToolV1(bun, host({ runtimeCommand: "bun", execPath: "/x/bun" })).command).toBe("/x/bun");
    const digest = "d".repeat(64), pins = { ["/repo/" + bun.pin.digests!.file]: JSON.stringify({ definitions: { Release: { const: { version: "1.4.2", distributions: [{ platform: "darwin", arch: "arm64", musl: false, archive: "a", bytes: 1, sha256: digest }] } } } }) };
    const found = resolveToolV1(bun, host({ pins, execPath: "/runtime/node", present: [`/repo/.cache/b/t/m/bun/${digest}/bun`] }));
    expect(found.source).toBe("provisioned");
    expect(found.pin.version).toBe("1.4.2");
  });
  test("a machine with a declared state directory finds its provisioned tools below it, not below the checkout", () => {
    const digest = "d".repeat(64), pins = { ["/repo/" + bun.pin.digests!.file]: JSON.stringify({ definitions: { Release: { const: { version: "1.4.2", distributions: [{ platform: "darwin", arch: "arm64", musl: false, archive: "a", bytes: 1, sha256: digest }] } } } }) }, declared = process.env.SEMIO_MACHINE_STATE_DIRECTORY;
    process.env.SEMIO_MACHINE_STATE_DIRECTORY = "/lab/s";
    try {
      expect(resolveToolV1(bun, host({ pins, execPath: "/runtime/node", present: [`/lab/s/b/t/m/bun/${digest}/bun`] })).source).toBe("provisioned");
      expect(resolveToolV1(bun, host({ pins, execPath: "/runtime/node", present: [`/repo/.cache/b/t/m/bun/${digest}/bun`] })).source).toBe("missing");
    } finally { if (declared === undefined) delete process.env.SEMIO_MACHINE_STATE_DIRECTORY; else process.env.SEMIO_MACHINE_STATE_DIRECTORY = declared; }
  });
  test("resolves the pinned CMake and Ninja from the actual archive layout", () => {
    const pin = findToolV1("cmake")!.pin.digests!.file;
    const pins = { [resolve("/repo",pin)]: readFileSync(new URL("../../../🏗️build/🧰️toolchains/🔣️.json",import.meta.url),"utf8") };
    for (const row of cppTools) {
      const path=resolve("/repo",row.path), entry=findToolV1(row.tool)!;
      const selected=resolveToolV1(entry,host({pins,platform:row.platform as NodeJS.Platform,architecture:row.arch,environment:{PATH:""},present:[path]}),undefined,0,row.command);
      expect(selected.command).toBe(path);
      expect(selected.source).toBe("provisioned");
    }
  });
  test("resolves installed Wasm tools from their managed partitions with an empty PATH", () => {
    const root = resolve("/repo");
    const binaryen = findToolV1("wasm-opt")!;
    const release = { version: "130", platforms: ["darwin", "linux", "win32"].map(platform => ({ platform, architecture: "arm64", sha256: "a".repeat(64), archive: "binaryen.tar.gz", bytes: 100 })) };
    const pins = { [resolve(root, binaryen.pin.digests!.file)]: JSON.stringify({ definitions: { Release: { const: release } } }) };
    for (const row of wasmTools) {
      const path = resolve(root, row.path);
      const result = resolveToolV1(findToolV1(row.tool)!, host({ root, pins, platform: row.platform as NodeJS.Platform, present: [path], environment: { PATH: "" } }));
      expect(result.command).toBe(path);
      expect(result.source).toBe("provisioned");
    }
  });
  test("builds the host and 16-digit placeholders of a provisioned Go", () => {
    const sha = "a".repeat(64), found = resolveToolV1(go, host({ pins: { ["/repo/" + BOOT]: bootstrap }, present: [`/repo/.cache/b/t/m/native/go/1.26.9/darwin-arm64-${sha.slice(0, 16)}/bin/go`] }));
    expect(found.source).toBe("provisioned");
  });
  test("finds the Tectonic the print pipeline retains below the tools partition by its rust target", () => {
    const file = "🧰️framework/🛍️products/📓️print/🔨️modules/🖨️tectonic-template-compilation/🔧️toolchain/🔣️.json", tectonic = findToolV1("tectonic")!, pins = { ["/repo/" + file]: readFileSync(resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../🛍️products/📓️print/🔨️modules/🖨️tectonic-template-compilation/🔧️toolchain/🔣️.json"), "utf8") };
    const found = resolveToolV1(tectonic, host({ pins, present: ["/repo/.cache/b/t/m/print/tectonic/aarch64-apple-darwin/tectonic"] }));
    expect(found.source).toBe("provisioned");
    expect(resolveToolV1(tectonic, host({ pins, architecture: "x64", present: ["/repo/.cache/b/t/m/print/tectonic/aarch64-apple-darwin/tectonic"] })).command).toBeNull();
    expect(resolveToolV1(tectonic, host({ pins, architecture: "x64", present: ["/repo/.cache/b/t/m/print/tectonic/x86_64-apple-darwin/tectonic"] })).source).toBe("provisioned");
  });
  test("runs a package script through its interpreter and refuses a platform the tool lacks", () => {
    const found = resolveToolV1(tsc, host({ runtimeCommand: "bun", execPath: "/x/bun", present: ["/repo/node_modules/typescript/bin/tsc"] }));
    expect(found.command).toBe("/x/bun");
    expect(found.prefix).toEqual(["/repo/node_modules/typescript/bin/tsc"]);
    expect(resolveToolV1(micromamba, host({ platform: "linux", present: ["/usr/bin/micromamba"] })).command).toBeNull();
  });
});

describe("tool environment", () => {
  const context = { root: "/repo", platform: "linux" as const };
  test("always drops IDE and debugger injections and lets the caller win", () => {
    const env = toolEnvironmentV1(findToolV1("bun")!, { PATH: "/bin", NODE_OPTIONS: "--inspect", VSCODE_INSPECTOR_OPTIONS: "x", CURSOR_TRACE_ID: "t", BUN_INSPECT: "1", BUN_JSC_x: "1", KEEP: "1" }, { EXTRA: "2", PATH: undefined }, context);
    expect(env).toEqual({ BUN_JSC_x: "1", KEEP: "1", EXTRA: "2", SEMIO_TOOL_RUN: "bun" });
  });
  test("lets an allowlist tool keep only the base and its own variables", () => {
    const env = toolEnvironmentV1(findToolV1("tar")!, { PATH: "/bin", HOME: "/h", SEMIO_X: "1", BAZEL_FOO: "1", SECRET: "s", LC_ALL: "C" }, {}, context);
    expect(Object.keys(env).sort()).toEqual(["HOME", "LC_ALL", "PATH", "SEMIO_TOOL_RUN", "SEMIO_X"]);
  });
  test("sets fixed values and cache directories without overriding what the environment already has", () => {
    expect(toolEnvironmentV1(findToolV1("uv")!, {}, {}, context).UV_PYTHON_DOWNLOADS).toBe("never");
    expect(toolEnvironmentV1(findToolV1("go")!, {}, {}, context).GOCACHE).toBe("/repo/.🧬semio/🦑️repo/⚡️cache/go");
    expect(toolEnvironmentV1(findToolV1("go")!, { GOCACHE: "/mine" }, {}, context).GOCACHE).toBe("/mine");
    expect(toolEnvironmentV1(findToolV1("go")!, {}, {}, { ...context, cacheDirectory: (...parts) => "/c/" + parts.join("/") }).GOCACHE).toBe("/c/go");
  });
  test("matches names with wildcards and ignores case on Windows only", () => {
    expect(toolEnvironmentNameMatchesV1("LC_*", "LC_ALL", "linux")).toBe(true);
    expect(toolEnvironmentNameMatchesV1("path", "PATH", "win32")).toBe(true);
    expect(toolEnvironmentNameMatchesV1("path", "PATH", "linux")).toBe(false);
  });
});

/** 📣️ Owned secondary invocations use the qualified primary; genuine sibling programs keep their own lookup. */
describe("declared primary invocations",()=>{
 test("closed neutral invocation declarations agree with Ajv",()=>{const validate=new Ajv({strict:true}).compile(invocationSchema);expect(validate(invocationCases)).toBe(true);const row=new Ajv({strict:true}).compile(invocationSchema.definitions.Invocation);expect(row(invocationCases.invocation)).toBe(true);for(const invalid of invocationCases.invalid)expect(row(invalid)).toBe(false);});
 for(const row of invocationCases.resolutions)test(`actual resolver retains declared invocation ${row.id}`,()=>{
  const base=findToolV1(row.tool)!,command=row.command??undefined,invocations=row.tool==="bun"?[invocationCases.invocation]:row.tool==="tsc"?[{command:"tscx",prefix:["x"]}]:[],entry={...base,commands:row.tool==="tsc"?[...base.commands,"tscx"]:base.commands,invocations},digest="d".repeat(64),pins=row.source==="provisioned"?{["/repo/"+base.pin.digests!.file]:JSON.stringify({definitions:{Release:{const:{version:"1.4.2",distributions:[{platform:"darwin",arch:"arm64",musl:false,archive:"a",bytes:1,sha256:digest}]}}}})}:{},environment={PATH:"/bin",PATHEXT:".EXE;.CMD;.BAT",...(row.source==="environment"?{SEMIO_TOOL_BUN:"/owned/bun"}:{}),...(row.tool==="cargo"?{SEMIO_TOOL_CARGO:"/owned/cargo"}:{})},actual=resolveToolV1(entry,host({platform:row.platform as "darwin"|"win32",environment,present:row.present,pins,runtimeCommand:row.source==="runtime"||row.source==="package-script"?"bun":"node",execPath:row.source==="runtime"||row.source==="package-script"?"/runtime/bun":"/runtime/node"}),undefined,0,command),declared=_.find(invocations,{command}),oraclePrefix=_.concat(row.tool==="tsc"?row.expected.prefix.slice(0,1):[],declared?.prefix??[]);
  expect(oraclePrefix).toEqual(row.expected.prefix);expect({command:actual.command,prefix:actual.prefix,suffix:actual.suffix??[]}).toEqual(row.expected);expect<unknown>(actual.source).toBe(row.source);
 });
 test("execution preserves prefix, caller arguments and suffix",()=>{
  const source=ts.createSourceFile("run.ts",readFileSync(new URL("../../🏃️run/🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),nodes:ts.VariableDeclaration[]=[];const visit=(node:ts.Node)=>{if(ts.isVariableDeclaration(node))nodes.push(node);ts.forEachChild(node,visit);};visit(source);const expression=(name:string)=>nodes.find(node=>node.name.getText(source)===name)!.initializer!.getText(source);
  for(const row of invocationCases.composition){const actual=runInNewContext(expression("fullArguments"),{resolution:{prefix:row.prefix,suffix:row.suffix},args:row.args}),oracle=_.concat(row.prefix,row.args,row.suffix);expect(JSON.parse(JSON.stringify(actual))).toEqual(row.expected);expect(oracle).toEqual(row.expected);}
 });
 test("a declared alias captures its primary pin exactly once",()=>{
  const row=invocationCases.invocation;
  const entry={...findToolV1("bun")!,pin:{state:"pinned" as const,version:{file:"version",format:"text" as const}}};
  let reads=0;
  const platform={...host({execPath:"/fixture/bun",runtimeCommand:"bun"}),pins:{read:()=>String(++reads)}};
  const actual=resolveToolV1(entry,platform,undefined,0,row.command);
  expect({reads,version:actual.pin.version,prefix:actual.prefix}).toEqual({reads:1,version:"1",prefix:row.prefix});
 });
 test("admission receives the originally requested alias",async()=>{
  const row=invocationCases.capacity, primary=findToolV1(row.primary)!;
  const owner={...primary,capacity:{mode:"admit" as const,operation:"primary",rules:[
   {command:row.requested,argumentsPrefix:row.args,operation:row.expected,kind:"test" as const}
  ]}};
  const registry={...TOOL_REGISTRY_V1,tools:TOOL_REGISTRY_V1.tools.map(tool=>tool.id===owner.id?owner:tool)};
  const stop=new Error("admission observed"), operations:string[]=[];
  await expect(runToolV1(owner.id,row.args,{
   registry,command:row.requested,trusted:true,host:host({execPath:"/fixture/bun",runtimeCommand:"bun"}),
   env:{SEMIO_LANGUAGE:"en"},admission:async ask=>{operations.push(ask.operation);throw stop;}
  })).rejects.toBe(stop);
  expect(operations).toEqual([row.expected]);
 });
});

/** 🧭️ The ordinary explicit root discovers the unchanged real CLI execution laws. */
test("ordinary library discovery imports the real owned-command suite",()=>{
 const root=fileURLToPath(new URL("../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🔬️workspace-contract/🟦️.ts",import.meta.url)),source=ts.createSourceFile(root,readFileSync(root,"utf8"),ts.ScriptTarget.Latest,true),imports=source.statements.filter(ts.isImportDeclaration).flatMap(node=>ts.isStringLiteral(node.moduleSpecifier)?[resolve(dirname(root),node.moduleSpecifier.text)]:[]),expected=resolve(root.slice(0,-invocationCases.discovery.root.length),invocationCases.discovery.suite);
 expect(imports.filter(value=>value===expected)).toHaveLength(1);
 const actual=readFileSync(expected,"utf8");expect(actual).toContain('["exec", "--light", "bunx", "--", "--version"]');expect(actual).toContain("signal outcomes agree with the neutral corpus");
});

/** 🪟️ Existing registered suffix normalization applies before invocation lookup. */
for(const row of invocationCases.projections)test(`bare-command suffix projection ${row.id}`,()=>{
 const base=findToolV1(row.commands[0])!,entry={...base,commands:row.commands,invocations:row.invocations},name=row.requested.replace(/\.(?:exe|cmd|bat)$/iu,""),declared=_.find(row.invocations,{command:name}),oracle={selected:declared?row.commands[0]:name,prefix:declared?.prefix??[]},actual=resolveToolV1(entry,host({platform:"win32",environment:{PATH:"/bin",PATHEXT:".EXE;.CMD;.BAT"},present:[`/bin/${row.selected}.exe`]}),undefined,0,row.requested);
 expect(oracle).toEqual({selected:row.selected,prefix:row.prefix});expect(actual.command).toBe(`/bin/${row.selected}.exe`);expect(actual.prefix).toEqual(row.prefix);
});

test("runtime filenames use a case-insensitive executable suffix",()=>{
 const tool={...findToolV1("bun")!,locate:[{kind:"runtime" as const}]},db=new Database(":memory:");
 try{
  for(const row of runtimeNames){
   const oracle=db.query("select ?1='bun' or (substr(?1,1,length(?1)-4)='bun' and lower(substr(?1,-4))='.exe') as matched").get(row.filename) as {matched:number};
   expect(Boolean(oracle.matched)).toBe(row.matched);
   const execPath="/fixture/"+row.filename;
   expect(resolveToolV1(tool,host({platform:"win32",architecture:"x64",execPath,runtimeCommand:"other"})).command).toBe(row.matched?execPath:null);
  }
 }finally{db.close();}
});
