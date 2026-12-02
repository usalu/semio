import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {createScriptProcessEnvelope,withScriptProcessEnvelope} from "@semio-tech/process/routing";
import {readOwnedBuildInvocationV1} from "../../../../🏗️build/📥️caller/🟦️.ts";
import {rootDevHubRequestV1,rootDevHubFreshCapabilitiesV1} from "../🟦️.ts";
import {rootCommandFreshCapabilitiesV1} from "../../../🌱️birth/🟦️.ts";
import {createRootDevScriptV1} from "../../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🎫️hub.json" with {type:"json"};
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import ts from "typescript";

test("hub birth keeps exact argv, release and declared selections",async()=>{
 const db=new Database(":memory:"),validate=new Ajv({strict:true}).compile(schema.$defs.HubRequest);
 try{for(const row of fixture.cases){const request=rootDevHubRequestV1(row.argv),oracle=db.query("select json_extract(?1,'$[0]')='dev' and json_extract(?1,'$[1]')='hub' and (json_array_length(?1)=2 or json_array_length(?1)=3 and json_extract(?1,'$[2]') like 'http://%' or json_array_length(?1)=4 and json_extract(?1,'$[2]')='--packages' and json_extract(?1,'$[3]') not like '--%' or json_array_length(?1)=5 and json_extract(?1,'$[2]') like 'http://%' and json_extract(?1,'$[3]')='--packages') accepted").get(JSON.stringify(row.argv)) as {accepted:number};expect(Boolean(request)).toBe(Boolean(oracle.accepted));expect(Boolean(request)).toBe(row.accepted);if(request)expect(validate(request)).toBe(true);}
 const argv=fixture.cases[2]!.argv,capabilities=await rootDevHubFreshCapabilitiesV1(process.cwd(),argv,{});expect(capabilities?.buildMode).toBe("release");expect(capabilities?.arguments).toEqual(["repo",...argv]);expect(capabilities?.selection).toEqual(["repo",...argv]);expect(capabilities?.launches).toEqual([["repo",...argv]]);
 expect(await rootCommandFreshCapabilitiesV1(process.cwd(),argv,{})).toEqual(capabilities);
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:dev-hub",maximumElapsedMilliseconds:10000},capabilities!,Date.now()),async original=>{expect(readOwnedBuildInvocationV1(process.cwd(),original,argv).buildMode).toBe("release");expect(()=>readOwnedBuildInvocationV1(process.cwd(),original,["dev","hub"])).toThrow();});
 await expect(rootDevHubFreshCapabilitiesV1(process.cwd(),argv,{SEMIO_BUILD_MODE:"prototype"})).rejects.toThrow();
 }finally{db.close();}
});

test("root owns Hub loading while neutral dispatch retains the original runtime",()=>{
 const root=readFileSync(resolve("📜️script.ts"),"utf8"),dev=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8");expect(root).toContain("createRootDevScriptV1");expect(root).toContain("🌎️hub/🚀️local-bootstrap/👷️dev-owner/🟦️.ts");expect(dev).toContain("readOwnedBuildInvocationV1(this.repoRoot, this.invocation, argv)");expect(dev).toContain('original.buildMode !== "release"');expect(dev).toContain("this.loadDevHubOwnerV1()");expect(dev).toContain("withRepositoryCompilerRuntimeEntriesV1(original.codeRoot, this.invocation, control");expect(dev).not.toContain('import("../../../../../../../🌎️hub');
});

test("dispatch refuses an incorrect Original before loading the Hub owner",async()=>{
 const argv=["dev","hub"],capabilities=await rootDevHubFreshCapabilitiesV1(process.cwd(),argv,{});let loads=0;const Command=createRootDevScriptV1(async()=>{loads++;throw Error("unexpected load");});
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:hub-refusal",maximumElapsedMilliseconds:10000},{...capabilities,buildMode:"prototype"},Date.now()),async original=>{const command=new Command(process.cwd(),process.cwd(),original);await expect(command.run(["hub"])).rejects.toThrow("release");});
 expect(loads).toBe(0);
});

test("Hub dispatch closes import stores before running its owner under runtime custody",()=>{
 const text=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),source=ts.createSourceFile("dev.ts",text,ts.ScriptTarget.Latest,true),events:string[]=[];let branch:ts.IfStatement|undefined;
 const find=(node:ts.Node):void=>{if(ts.isIfStatement(node)&&node.expression.getText(source)==='segments[0] === "hub"')branch=node;ts.forEachChild(node,find);};find(source);expect(branch).toBeDefined();
 const visit=(node:ts.Node):void=>{if(ts.isCallExpression(node)){const name=node.expression.getText(source);if(name==="withRepositoryCompilerRuntimeEntriesV1"){events.push("runtime-open");ts.forEachChild(node,visit);events.push("runtime-close");return;}if(name==="withRepositoryCacheStoreV1"){const partition=node.arguments[1];if(partition&&ts.isStringLiteral(partition)){events.push(partition.text+"-open");ts.forEachChild(node,visit);events.push(partition.text+"-close");return;}}if(name==="this.loadDevHubOwnerV1")events.push("load");if(name.endsWith(".run")&&name.includes("new Owner")){expect(name).toContain("this.invocation");expect(node.arguments[0]?.getText(source)).toBe("segments.slice(1)");events.push("run");}}ts.forEachChild(node,visit);};visit(branch!);
 const db=new Database(":memory:");try{const expected=["runtime-open","dependencies-open","products-open","load","products-close","dependencies-close","run","runtime-close"],oracle=db.query("select json_group_array(value) steps from json_each(?)").get(JSON.stringify(expected)) as {steps:string};expect(events).toEqual(JSON.parse(oracle.steps));}finally{db.close();}
});
