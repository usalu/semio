import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {createScriptProcessEnvelope,withScriptProcessEnvelope} from "@semio-tech/process/routing";
import {readOwnedBuildInvocationV1} from "../../../../🏗️build/📥️caller/🟦️.ts";
import {rootDevHubFreshCapabilitiesV1} from "../🟦️.ts";
import {rootDevHubRequestV1} from "../🌐️hub-request/🟦️.ts";
import {rootCommandFreshCapabilitiesV1} from "../../../🌱️birth/🟦️.ts";
import {DevScript} from "../../🟦️.ts";
import {loadRootCommandOwnerV1,rootCommandRegistryV1} from "../../../🗂️registry/🟦️.ts";
import registrySchema from "../../../🗂️registry/🧬️schema/🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import authoringSchema from "../../../../🏗️build/🧬️schema/📥️authoring.json" with {type:"json"};
import fixture from "./🎫️hub.json" with {type:"json"};
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import ts from "typescript";

test("hub birth keeps exact argv, release and declared selections",async()=>{
 const db=new Database(":memory:"),validate=new Ajv({strict:true}).compile(schema.$defs.HubRequest);
 try{for(const row of fixture.cases){const request=rootDevHubRequestV1(row.argv),oracle=db.query("with request(v, people) as (select case when json_extract(?1,'$[#-1]')='--test-people' then json_remove(?1,'$[#-1]') else ?1 end, json_extract(?1,'$[#-1]') is '--test-people') select (json_extract(v,'$[0]')='dev' and json_extract(v,'$[1]')='hub' and (json_array_length(v)=2 or json_array_length(v)=3 and json_extract(v,'$[2]') like 'http://%' or json_array_length(v)=4 and json_extract(v,'$[2]')='--packages' and json_extract(v,'$[3]') not like '--%' or json_array_length(v)=5 and json_extract(v,'$[2]') like 'http://%' and json_extract(v,'$[3]')='--packages')) and (not people or json_array_length(v)=2 or json_extract(v,'$[2]')='--packages' or json_extract(v,'$[2]') like 'http://127.0.0.1:%') accepted from request").get(JSON.stringify(row.argv)) as {accepted:number};expect(Boolean(request)).toBe(Boolean(oracle.accepted));expect(Boolean(request)).toBe(row.accepted);if(request)expect(validate(request)).toBe(true);}
 const argv=fixture.cases[2]!.argv,capabilities=await rootDevHubFreshCapabilitiesV1(process.cwd(),argv,{});expect(capabilities?.buildMode).toBe("release");expect(capabilities?.arguments).toEqual(["repo",...argv]);expect(capabilities?.selection).toEqual(["repo",...argv]);expect(capabilities?.launches).toEqual([["repo",...argv]]);
 expect<unknown>(await rootCommandFreshCapabilitiesV1(process.cwd(),argv,{})).toEqual(capabilities);
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:dev-hub",maximumElapsedMilliseconds:10000},capabilities!,Date.now()),async original=>{expect(readOwnedBuildInvocationV1(process.cwd(),original,argv).buildMode).toBe("release");expect(()=>readOwnedBuildInvocationV1(process.cwd(),original,["dev","hub"])).toThrow();});
 await expect(rootDevHubFreshCapabilitiesV1(process.cwd(),argv,{SEMIO_BUILD_MODE:"prototype"})).rejects.toThrow();
 }finally{db.close();}
});

test("hub birth admits only bounded authored resources for the exact release request",async()=>{
 const argv=fixture.cases[2]!.argv,original=(await rootDevHubFreshCapabilitiesV1(process.cwd(),argv,{}))!;
 const authored={...original,native:{...original.native,child:{...original.native.child,maximumElapsedMilliseconds:86400000}}};
 const issue=(value:unknown)=>rootDevHubFreshCapabilitiesV1(process.cwd(),argv,{SEMIO_SCRIPT_CAPABILITIES:JSON.stringify(value)});
 expect(original.native.child.maximumElapsedMilliseconds).toBe(14400000);
 const validate=new Ajv({strict:true}).compile(authoringSchema);
 for(const row of fixture.childLimits){const candidate={...authored,native:{...authored.native,child:{...authored.native.child,maximumElapsedMilliseconds:row.milliseconds}}};expect(validate(candidate)).toBe(row.accepted);if(row.accepted)expect(await issue(candidate)).toEqual(candidate);else await expect(issue(candidate)).rejects.toThrow();}
 expect(await issue(authored)).toEqual(authored);
 await expect(issue({...authored,buildMode:"prototype"})).rejects.toThrow();
 await expect(issue({...authored,arguments:["repo","dev","hub"]})).rejects.toThrow();
 await expect(issue({...authored,selection:["repo","dev","hub"]})).rejects.toThrow();
 await expect(issue({...authored,launches:[["repo","dev","hub"]]})).rejects.toThrow();
 await expect(issue({...authored,tool:"other"})).rejects.toThrow();
 await expect(issue({...authored,native:{...authored.native,child:{...authored.native.child,maximumElapsedMilliseconds:86400001}}})).rejects.toThrow();
});

test("the neutral registry locates the lazy Hub command in its physical package",async()=>{
 const root=process.cwd(),registry=rootCommandRegistryV1(),validate=new Ajv({strict:true}).compile(registrySchema);
 expect(validate(registry)).toBe(true);
 const selected=registry.commands.find(row=>row.id==="dev")!.routes!.find(row=>row.segments.join(" ")==="hub")!.owner!;
 expect(new Bun.Transpiler({loader:"ts"}).scan(readFileSync(join(root,selected.packageRoot,"📜️script.ts"),"utf8")).exports).toContain(selected.loader);
 const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR;
 if(!artifacts)throw Error("Test artifact directory required");
 const box=mkdtempSync(join(artifacts,"root-owner-")),packageRoot=join(box,selected.packageRoot);
 try{
  mkdirSync(packageRoot,{recursive:true});
  writeFileSync(join(packageRoot,"📜️script.ts"),`export const ${selected.loader}=async()=>class TestPackageCommand {run(segments){return segments.join("|")}};`);
  const loaded=await loadRootCommandOwnerV1(box,"dev",["hub","optional-tail"]);
  expect(loaded.packageRoot).toBe(packageRoot);
  expect(loaded.Owner.name).toBe("TestPackageCommand");
  expect<unknown>(new loaded.Owner(packageRoot,box,{} as never).run(["one","two"])).toBe("one|two");
  await expect(loadRootCommandOwnerV1(box,"dev",["storybook"])).rejects.toThrow("declared-root-route-package-owner-required");
 }finally{rmSync(box,{recursive:true,force:true});}
 const coordinator=readFileSync(resolve("📜️script.ts"),"utf8");
 expect(coordinator).not.toContain("🌎️hub/");
});

test("dispatch refuses an incorrect Original before loading the Hub owner",async()=>{
 const argv=["dev","hub"],capabilities=await rootDevHubFreshCapabilitiesV1(process.cwd(),argv,{});let loads=0;class Command extends DevScript {protected override async loadDevHubOwnerV1():Promise<never>{loads++;throw Error("unexpected load");}}
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:hub-refusal",maximumElapsedMilliseconds:10000},{...capabilities,buildMode:"prototype"},Date.now()),async original=>{const command=new Command(process.cwd(),process.cwd(),original);await expect(command.run(["hub"])).rejects.toThrow("release");});
 expect(loads).toBe(0);
});

test("Hub dispatch closes import stores before running its owner under runtime custody",()=>{
 const text=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),source=ts.createSourceFile("dev.ts",text,ts.ScriptTarget.Latest,true),events:string[]=[];let branch:ts.IfStatement|undefined;
 const find=(node:ts.Node):void=>{if(ts.isIfStatement(node)&&node.expression.getText(source)==='segments[0] === "hub"')branch=node;ts.forEachChild(node,find);};find(source);expect(branch).toBeDefined();
 const visit=(node:ts.Node):void=>{if(ts.isCallExpression(node)){const name=node.expression.getText(source);if(name==="withRepositoryCompilerRuntimeEntriesV1"){events.push("runtime-open");ts.forEachChild(node,visit);events.push("runtime-close");return;}if(name==="withRepositoryCacheStoreV1"){const partition=node.arguments[1];if(partition&&ts.isStringLiteral(partition)){events.push(partition.text+"-open");ts.forEachChild(node,visit);events.push(partition.text+"-close");return;}}if(name==="this.loadDevHubOwnerV1")events.push("load");if(name.endsWith(".run")&&name.includes("new Owner")){expect(name).toContain("this.invocation");expect(node.arguments[0]?.getText(source)).toBe("segments.slice(1)");events.push("run");}}ts.forEachChild(node,visit);};visit(branch!);
 const db=new Database(":memory:");try{const expected=["runtime-open","dependencies-open","products-open","load","products-close","dependencies-close","run","runtime-close"],oracle=db.query("select json_group_array(value) steps from json_each(?)").get(JSON.stringify(expected)) as {steps:string};expect(events).toEqual(JSON.parse(oracle.steps));}finally{db.close();}
});
