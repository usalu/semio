import {registeredToolExecutableV1} from "../../../../../../../../../🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts";
import { expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import Ajv from "ajv";
import type { FunctionDeclaration, IfStatement, Node, Statement } from "typescript";
import { readRegisteredTestRoute } from "../../../../../🧪️tests/🔬️typescript-package-commands/🧭️route-context/🟦️.ts";
import {testSandboxEnvironmentV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎛️execution/🟦️.ts";
import {cargoExecutionSchemaV1 as cargoExecutionSchema} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️execution/🟦️.ts";
import { validateJsonSchemaSubset } from "@semio-tech/schema-validator-ts";
import * as toml from "@iarna/toml";
import { getWorkspaceRoot } from "../../../../../🗂️workspaces/🟦️.ts";
import { repositoryCargoTestPolicyV1 } from "../../../../../🏃️process/🦀️cargo/🔣️policy/🟦️.ts";

const root = getWorkspaceRoot();
const owner = resolve(import.meta.dir, "../..");
const corpus = JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/📋️owner-cmd-policy/🔣️.json"), "utf8")) as { version: number; cases: { id: string; manifest?: string; cwd?: string; manifestText?: string; classification: string; policy: string;callerMode:string;environmentMode:string }[] };
const neutralCargo = join(root, "🧰️framework/🔨️modules/🏃️process/🧪️testing/🦀️cargo");
const validatePolicy = new Ajv({ strict: true }).compile(JSON.parse(readFileSync(join(neutralCargo, "🧬️schema/🔣️.json"), "utf8")));
const foreignPolicy = JSON.parse(readFileSync(join(neutralCargo, "🧪️tests/🧫️fixtures/🔣️.json"), "utf8")).policies[0];
/** 📨️ Authors each original test operation before its selected owner is inspected. */
function ownerInvocation(manifest: string, cwd: string, program: string, args: string[], artifactDirectory: string, maximumElapsedMilliseconds: number, started: number,mode:string): string {
  return JSON.stringify({ version: 1, policy: { version: 1, owner: "native-owner-command-original-law", maximumElapsedMilliseconds }, deadlineEpochMilliseconds: started + maximumElapsedMilliseconds, capabilities: { version: 1, buildMode: mode, repositoryRoot: root, codeRoot: root, artifactDirectory, command: { kind: "native-owner-command", manifest, workingDirectory: cwd, program, arguments: args }, transport: { maximumBytes: 67108864, maximumLines: 65536 }, child: { maximumElapsedMilliseconds }, network: { offline: true } } });
}

const child = 'await Bun.write(process.env.SEMIO_OWNER_POLICY_RECEIPT, JSON.stringify({policy: process.env.SEMIO_CARGO_TEST_POLICY ? JSON.parse(process.env.SEMIO_CARGO_TEST_POLICY) : null, context: JSON.parse(process.env.SEMIO_PROCESS_OWNER_CONTEXT), workspace: process.env.SEMIO_WORKSPACE_ROOT})); console.log("[native-owner-command-policy] child=" + (process.env.SEMIO_CARGO_TEST_POLICY ? "owned" : "absent"));';

test("native owner command portable corpus admits independent Ajv", () => {
  expect(new Set(corpus.cases.map(row => row.id)).size).toBe(corpus.cases.length);
  expect(validatePolicy(foreignPolicy), JSON.stringify(validatePolicy.errors)).toBe(true);
});

for (const row of corpus.cases) test(row.id, () => {
  const started = Date.now();
  const artifacts = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!artifacts) throw Error("SEMIO_TEST_ARTIFACT_DIR must name caller-owned ticket output");
  mkdirSync(artifacts, { recursive: true });
  const output = mkdtempSync(join(artifacts, "native-owner-command-"));
  const receiptPath = join(output, "receipt.json");
  let manifest = row.manifest, cwd = row.cwd;
  if (row.manifestText) {
    const path = join(output, "Cargo.toml");
    writeFileSync(path, row.manifestText);
    manifest = relative(root, path).replaceAll("\\", "/");
    cwd = relative(root, output).replaceAll("\\", "/");
  }
  const document = toml.parse(readFileSync(resolve(root, manifest!), "utf8")) as { package?: { name?: string }; workspace?: object };
  const classification = document.package?.name ? "package" : document.workspace ? "workspace" : "invalid";
  expect(classification).toBe(row.classification);
  const env = { ...process.env, SEMIO_WORKSPACE_ROOT: join(root,"unissued-pinned-lane"), SEMIO_SCRIPT_PROCESS_INVOCATION: ownerInvocation(manifest!, cwd!, process.execPath, ["--eval", child], output, 15000, started,row.callerMode), SEMIO_BUILD_MODE:row.environmentMode,CARGO_TARGET_DIR: output, SEMIO_CARGO_TEST_POLICY: JSON.stringify(foreignPolicy), SEMIO_TEST_LEVEL: "fundamental", SEMIO_OWNER_POLICY_RECEIPT: receiptPath, SEMIO_TEST_ARTIFACT_DIR: output };
  const command = [process.execPath, join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/📜️script.ts"), "native", "owner-command", "--manifest", manifest!, "--cwd", cwd!, "--", process.execPath, "--eval", child];
  const result = Bun.spawnSync(command, { cwd: root, env, stdout: "pipe", stderr: "pipe" });
  writeFileSync(join(output, "stdout.log"), result.stdout);
  writeFileSync(join(output, "stderr.log"), result.stderr);
  if (row.policy === "refused") {
    expect(result.exitCode).not.toBe(0);
    expect(new TextDecoder().decode(result.stderr)).toContain("Native owner requires a package or workspace manifest");
    expect(existsSync(receiptPath)).toBe(false);
  } else {
    expect(result.exitCode, new TextDecoder().decode(result.stderr)).toBe(0);
    const receipt = JSON.parse(readFileSync(receiptPath, "utf8"));
    expect(receipt.context.cwd).toBe(resolve(root, cwd!));
    expect(receipt.workspace).toBe(root);
    if (row.policy === "owned") {
      expect(validatePolicy(receipt.policy), JSON.stringify(validatePolicy.errors)).toBe(true);
      expect(receipt.policy).toEqual(repositoryCargoTestPolicyV1(manifest!, resolve(root, cwd!), {...env,SEMIO_WORKSPACE_ROOT:root,SEMIO_BUILD_MODE:row.callerMode}));
      expect(receipt.policy.mode).toBe(row.callerMode);
      expect(receipt.policy.manifestPath).toBe(resolve(root, manifest!));
      expect(receipt.policy).not.toEqual(foreignPolicy);
    } else expect(receipt.policy).toBeNull();
  }
  console.log(`[native-owner-command-policy] ${row.id}: ${row.policy}; oracle=${classification}`);
}, 15000);

test("interactive dashboard delegates its native owner progress", () => {
  const project=JSON.parse(readFileSync(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📦️packages/🦀️rust/📋️project.json"),"utf8"));
  expect(project.targets.run.options.env?.SEMIO_NATIVE_OWNER_PROGRESS).toBe("delegated");
  expect(project.targets.build.options.env?.SEMIO_NATIVE_OWNER_PROGRESS).toBeUndefined();
});

test("native progress follows the declared owner and preserves independent child output", async () => {
  const started = Date.now();
  const corpus:{version:number;durationMs:number;cases:{id:string;mode:string;wrapperProgress:boolean}[];artifactEnvironment:{route:string;defaultRelativeRoot:string}}=JSON.parse(readFileSync(join(owner,"🧪️tests/🧫️fixtures/📣️progress/🔣️.json"),"utf8"));
  const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR;
  if(!artifacts)throw Error("SEMIO_TEST_ARTIFACT_DIR must name caller-owned ticket output");
  const output=mkdtempSync(join(artifacts,"native-progress-"));
  const workspace=JSON.parse(readFileSync(join(owner,"🧪️tests/🧫️fixtures/📋️owner-cmd-policy/🔣️.json"),"utf8")).cases.find((row:{classification:string})=>row.classification==="workspace");
  const manifest=join(root,workspace.manifest),cwd=join(root,workspace.cwd);
  const {build}=await import("esbuild");
  const compiled=await build({stdin:{contents:`setTimeout(()=>console.log("interactive-ready"),${corpus.durationMs});`,loader:"js"},write:false,platform:"node",format:"esm"});
  const code=compiled.outputFiles[0]!.text;
  const collect=async(args:string[],environment:NodeJS.ProcessEnv)=>{
    const process=Bun.spawn(args,{cwd:root,env:environment,stdout:"pipe",stderr:"pipe"});
    const [stdout,stderr,status]=await Promise.all([new Response(process.stdout).text(),new Response(process.stderr).text(),process.exited]);
    return {stdout,stderr,status};
  };
  const wrapper=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/📜️script.ts");
  const [oracle,...observed]=await Promise.all([collect(["node","--eval",code],process.env),...corpus.cases.map((row:{mode:string})=>collect([process.execPath,wrapper,"native","owner-command","--manifest",relative(root,manifest),"--cwd",relative(root,cwd)||".","--","node","--eval",code],{...process.env,SEMIO_NATIVE_OWNER_PROGRESS:row.mode,SEMIO_TEST_ARTIFACT_DIR:output,CARGO_TARGET_DIR:output,SEMIO_SCRIPT_PROCESS_INVOCATION:ownerInvocation(relative(root,manifest),relative(root,cwd)||".","node",["--eval",code],output,180000,started,"prototype")}))]);
  expect(oracle.status,oracle.stderr).toBe(0);
  for(let index=0;index<corpus.cases.length;index++){
    const row=corpus.cases[index],result=observed[index]!;
    writeFileSync(join(output,`${row.id}.stdout.log`),result.stdout);writeFileSync(join(output,`${row.id}.stderr.log`),result.stderr);
    expect(result.status,result.stderr).toBe(0);
    expect(result.stdout.split(/\r?\n/).filter(line=>line.startsWith("interactive-ready")).join("\n")+"\n").toBe(oracle.stdout);
    expect(/\[native:owner-command\] (?:still running after|läuft seit) \d+ s/u.test(result.stderr),row.id).toBe(row.wrapperProgress);
  }
},180000);

test("dashboard-selected owner tests allocate their output without manual environment setup", async () => {
  const corpus=JSON.parse(readFileSync(join(owner,"🧪️tests/🧫️fixtures/📣️progress/🔣️.json"),"utf8")),ts=(await import("typescript")).default;
  const family=readRegisteredTestRoute(root,corpus.artifactEnvironment.route),source=ts.createSourceFile(family.path,family.text,ts.ScriptTarget.Latest,true);
  const found:IfStatement[]=[];
  const find=(node:Node):void=>{if(ts.isIfStatement(node)&&node.expression.getText(source)===`segments[0] === "${corpus.artifactEnvironment.route}"`)found.push(node);ts.forEachChild(node,find);};
  find(source);
  const selected=found[0];
  if(selected===undefined)throw new Error("The dashboard-selected owner-test route is missing");
  const environmentPath=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🧪️test-output/🟦️.ts"),environmentSyntax=ts.createSourceFile(environmentPath,readFileSync(environmentPath,"utf8"),ts.ScriptTarget.Latest,true),environmentDeclaration=environmentSyntax.statements.find((node:Statement):node is FunctionDeclaration=>ts.isFunctionDeclaration(node)&&node.name?.text==="repoTestArtifactEnvironment");
  if(environmentDeclaration===undefined)throw new Error("repoTestArtifactEnvironment is missing");
  const environmentSource=environmentDeclaration.getText(environmentSyntax).replace(/^export /,"");
  const compilers=[(text:string)=>new Bun.Transpiler({loader:"ts"}).transformSync(text),(text:string)=>ts.transpileModule(text,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText];
  for(const compile of compilers){
    const allocate=new Function("resolve","mkdirSync","testSandboxEnvironmentV1",compile(environmentSource)+";return repoTestArtifactEnvironment;")(resolve,()=>{},testSandboxEnvironmentV1);
    let observed:NodeJS.ProcessEnv|undefined;
    const run=new Function("process","resolveTestLevel","join","repoTestArtifactEnvironment","runRepositoryTestCommand",compile(`async function execute(context:{repoRoot:string},segments:string[]){${selected.getText(source)}}`)+";return execute;")({env:{},execPath:process.execPath},()=>{},join,(repo:string,route:string)=>allocate(repo,route,Object.fromEntries(Object.entries(process.env).filter(([name])=>name!=="SEMIO_TEST_ARTIFACT_DIR"))),async(_command:string,_args:string[],options:{env:NodeJS.ProcessEnv})=>{observed=options.env;});
    await run({repoRoot:root},[corpus.artifactEnvironment.route]);
    const artifacts=observed?.SEMIO_TEST_ARTIFACT_DIR??"";expect(artifacts.endsWith(join("artifacts",corpus.artifactEnvironment.route))).toBe(true);expect(existsSync(artifacts)).toBe(true);expect(relative(resolve(root,corpus.artifactEnvironment.defaultRelativeRoot),artifacts).startsWith("..")).toBe(true);
  }
});


test("native caller capability corpus agrees with independent strict Ajv", async () => {
  const schema = (await import("../../📥️invocation/🧬️schema/🔣️.json")).default, corpus = (await import("../../📥️invocation/🧪️tests/🧫️fixtures/🔣️.json")).default;
  const admits = new Ajv({ strict: true }).addSchema(cargoExecutionSchema).compile(schema);
  for (const row of corpus.cases) { expect(admits(row.value), row.id).toBe(row.accepted); expect(validateJsonSchemaSubset(schema, row.value,schema,[cargoExecutionSchema]).length === 0, row.id).toBe(row.accepted); }
});

test("actual native receiving command refuses a different original caller command before child acquisition", () => {
  const started = Date.now(), artifacts = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!artifacts) throw Error("Caller-owned ticket output required");
  const output = mkdtempSync(join(artifacts, "native-capability-")), row = corpus.cases.find(row => row.classification === "workspace")!;
  const manifest = row.manifest!, cwd = row.cwd!, requestedManifest = relative(root, join(output, "unacquired", "Cargo.toml")), code = 'console.log("foreign acquisition occurred")';
  const wire = ownerInvocation(manifest, cwd, process.execPath, ["--eval", 'console.log("original command")'], output, 15000, started,"prototype");
  const oracle = Bun.spawnSync([registeredToolExecutableV1("node"), "--eval", 'console.log(JSON.stringify(JSON.stringify(JSON.parse(process.argv[1]).capabilities.command.arguments) === JSON.stringify(["--eval",process.argv[2]])))', wire, code]);
  expect(oracle.exitCode).toBe(0); expect(JSON.parse(new TextDecoder().decode(oracle.stdout))).toBe(false);
  const observations = ["different-command", "missing-child", "zero-child"].map(id => {
    const original = JSON.parse(id === "different-command" ? wire : ownerInvocation(manifest, cwd, process.execPath, ["--eval", code], output, 15000, started,"prototype"));
    if (id === "missing-child") delete original.capabilities.child;
    if (id === "zero-child") original.capabilities.child.maximumElapsedMilliseconds = 0;
    const actual = Bun.spawnSync([process.execPath, join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/📜️script.ts"), "native", "owner-command", "--manifest", id === "different-command" ? requestedManifest : manifest, "--cwd", cwd, "--", process.execPath, "--eval", code], { cwd: root, env: { ...process.env, SEMIO_SCRIPT_PROCESS_INVOCATION: JSON.stringify(original), CARGO_TARGET_DIR: output }, stdout: "pipe", stderr: "pipe" });
    writeFileSync(join(output, `${id}.stdout.log`), actual.stdout); writeFileSync(join(output, `${id}.stderr.log`), actual.stderr);
    return { id, code: actual.exitCode, stderr: new TextDecoder().decode(actual.stderr), stdout: new TextDecoder().decode(actual.stdout) };
  });
  for (const actual of observations) {
    expect(actual.code, actual.id).not.toBe(0);
    expect(actual.stderr, actual.id).toContain(actual.id === "different-command" ? "Original native caller command refused" : "Original native caller capabilities required");
    expect(actual.stdout, actual.id).not.toContain("foreign acquisition occurred");
  }
}, 15000);

/** ⏳️ The native child grant covers a fleet-loaded compiler-writer wait plus the compile: at least two hours, within the schema ceiling. */
test("native owner child grant outlasts a loaded compiler queue", () => {
  const policy = JSON.parse(readFileSync(resolve(import.meta.dir, "../../🔣️policy.json"), "utf8")) as { child: { maximumElapsedMilliseconds: number } };
  expect(policy.child.maximumElapsedMilliseconds).toBeGreaterThanOrEqual(2 * 3600000);
  expect(policy.child.maximumElapsedMilliseconds).toBeLessThanOrEqual(86400000);
});
