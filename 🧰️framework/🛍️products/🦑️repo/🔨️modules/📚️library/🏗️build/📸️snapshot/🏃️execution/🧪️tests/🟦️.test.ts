import {afterAll,test,expect} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {buildSync} from "esbuild";
import fixture from "./🔣️.json";
import {projectSnapshotExecutionV1,snapshotExecutionRootsV1} from "../🟨️.mjs";
import {readBuildGraphV1} from "../../../🕸️graph/📜️contract/🟦️.ts";
import {literalCommandTokensV1} from "../../../📤️arguments/🟨️.mjs";

const directory=resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!);mkdirSync(directory,{recursive:true});
const base=mkdtempSync(join(directory,"projection-")),slash=(path:string)=>path.replaceAll("\\","/");
afterAll(()=>rmSync(base,{recursive:true,force:true}));

test("digest execution projects only the proven native outer script",()=>{
 const live=join(base,"live"),source=join(base,"snapshot"),script="📜️script.ts";
 for(const [root,value] of [[live,"live"],[source,"snapshot"]]){mkdirSync(root,{recursive:true});writeFileSync(join(root,script),`console.log(${JSON.stringify(value)})`);}
 for(const row of fixture.cases){
  const child={kind:"native-owner-command",manifest:"Cargo.toml",workingDirectory:".",program:"bun",arguments:[slash(join(source,script)),"tail"]};
  const wrapper=["repo","driver.ts","native","owner-command","--manifest","Cargo.toml","--cwd",".","--",child.program,...child.arguments].map(value=>JSON.stringify(value)).join(" ");
  const execution={kind:"command",ownerArguments:true,cwd:".",nativeOwnerCommand:child,command:wrapper},graph={version:1,projects:{app:{name:"app",root:".",targets:{build:{execution}}}},dependencies:[]};
  const result=projectSnapshotExecutionV1(graph as never,row.mode==="digest"?{live,source}:undefined) as any,actual=result.projects.app.targets.build.execution.nativeOwnerCommand;
  expect(readBuildGraphV1(result)).toBe(result);
  const output=Bun.spawnSync([process.execPath,...actual.arguments],{cwd:live,stdout:"pipe",stderr:"pipe"});
  expect(output.exitCode).toBe(0);expect(output.stdout.toString().trim()).toBe(row.expected);
  const oracle=buildSync({absWorkingDir:live,entryPoints:[actual.arguments[0]],bundle:true,write:false,metafile:true,platform:"node"});
  expect(slash(resolve(live,Object.keys(oracle.metafile!.inputs)[0]!))).toBe(slash(join(row.expected==="live"?live:source,script)));
  expect(actual.arguments[1]).toBe("tail");expect(graph.projects.app.targets.build.execution.nativeOwnerCommand.arguments[0]).toBe(slash(join(source,script)));
  expect(result.projects.app.targets.build.execution.command).toContain(JSON.stringify(actual.arguments[0]));
 }
});

test("only a matching digest receipt admits the live projection",async()=>{
 const live=join(base,"live"),source=join(base,"snapshot"),path=join(base,"receipt.json"),digest="sha256:"+"a".repeat(64);
 mkdirSync(live,{recursive:true});mkdirSync(source,{recursive:true});
 const environment={SEMIO_SOURCE_SNAPSHOT_RECEIPT:path,SEMIO_SOURCE_SNAPSHOT:digest},receipt={version:1,digest,files:1,copied:0,removed:0,rounds:1,consistent:true,seconds:0,liveRoot:live,snapshotRoot:source,mode:"digest"};
 writeFileSync(path,JSON.stringify(receipt));expect(await snapshotExecutionRootsV1(environment,live)).toEqual({live,source});
 writeFileSync(path,JSON.stringify({...receipt,mode:"root"}));expect(await snapshotExecutionRootsV1(environment,live)).toBeUndefined();
 writeFileSync(path,JSON.stringify(receipt));expect(await snapshotExecutionRootsV1({...environment,SEMIO_SOURCE_SNAPSHOT:"sha256:"+"b".repeat(64)},live)).toBeUndefined();
 expect(await snapshotExecutionRootsV1(environment,source)).toBeUndefined();
});

test("configuration overrides and absolute working directories preserve exact child custody",()=>{
 const live=join(base,"live"),source=join(base,"snapshot"),script=slash(join(source,"📜️script.ts")),child={kind:"native-owner-command",manifest:"Cargo.toml",workingDirectory:source,program:"bun",arguments:[script,"literal "+source]};
 const wrapper=["repo","driver.ts","native","owner-command","--manifest",child.manifest,"--cwd",source,"--",child.program,...child.arguments].map(value=>JSON.stringify(value)).join(" "),execution={kind:"command",cwd:source,nativeOwnerCommand:child,command:wrapper};
 const graph={version:1,projects:{app:{name:"app",root:".",targets:{build:{execution,configurations:{special:{execution:{...execution}},environment:{execution:{env:{A:"b"}}}}},refused:{execution:{...execution,command:wrapper+" \"extra\""}}}}},dependencies:[]};
 const result=projectSnapshotExecutionV1(graph as never,{live,source}) as any,target=result.projects.app.targets.build,actual=target.execution.nativeOwnerCommand;
 expect(actual.workingDirectory).toBe(slash(live));expect(target.execution.cwd).toBe(slash(live));expect(actual.arguments).toEqual([slash(join(live,"📜️script.ts")),"literal "+source]);
 expect(target.configurations.special.execution.nativeOwnerCommand).toEqual(actual);expect(result.projects.app.targets.refused.execution).toBe(graph.projects.app.targets.refused.execution);
 expect(target.configurations.environment).toBe(graph.projects.app.targets.build.configurations.environment);
});

test("process wrappers and plugin catalogs use live outputs while unrelated fields stay intact",()=>{
 const live=join(base,"live"),source=join(base,"snapshot"),script="📜️script.ts",child=slash(join(source,script)),catalog=slash(join(source,fixture.catalog.path));
 for(const [root,value] of [[live,"live"],[source,"snapshot"]]){mkdirSync(root,{recursive:true});writeFileSync(join(root,script),`console.log(${JSON.stringify(value)})`);}
 const wrapper=["repo",fixture.process.driver,"owner-command","--cwd",".","--","repo",child,...fixture.process.tail].map(value=>JSON.stringify(value)).join(" "),env={SEMIO_PLUGIN_CATALOG:catalog,OTHER_PATH:catalog},execution={kind:"command",ownerArguments:true,command:wrapper,env};
 const graph={version:1,projects:{app:{name:"app",root:".",targets:{build:{execution,configurations:{special:{execution:{env}}}},configured:{execution:{kind:"command",command:"repo source"},configurations:{special:{execution:{env}}}},spoof:{execution:{...execution,command:wrapper.replace(fixture.process.driver,"tools/owner-command/📜️script.ts")}},unowned:{execution:{...execution,ownerArguments:false}}}}},dependencies:[]};
 const result=projectSnapshotExecutionV1(graph as never,{live,source}) as any,target=result.projects.app.targets.build,words=literalCommandTokensV1(target.execution.command),actual=words[7];
 expect(readBuildGraphV1(result)).toBe(result);expect(actual).toBe(slash(join(live,script)));expect(words.slice(8)).toEqual(fixture.process.tail);
 const output=Bun.spawnSync([process.execPath,actual],{cwd:live,stdout:"pipe",stderr:"pipe"});expect(output.exitCode).toBe(0);expect(output.stdout.toString().trim()).toBe("live");
 const oracle=buildSync({absWorkingDir:live,entryPoints:[actual],bundle:true,write:false,metafile:true,platform:"node"});expect(slash(resolve(live,Object.keys(oracle.metafile!.inputs)[0]!))).toBe(slash(join(live,script)));
 for(const value of [target.execution.env,target.configurations.special.execution.env,result.projects.app.targets.configured.configurations.special.execution.env]){expect(value.SEMIO_PLUGIN_CATALOG).toBe(slash(join(live,fixture.catalog.path)));expect(value.OTHER_PATH).toBe(catalog);}
 expect(result.projects.app.targets.spoof.execution.command).toBe(graph.projects.app.targets.spoof.execution.command);expect(result.projects.app.targets.unowned.execution.command).toBe(wrapper);
 const absolute=wrapper.replace(fixture.process.driver,slash(join(source,fixture.process.driver))),withAbsolute={version:1,projects:{app:{name:"app",root:".",targets:{build:{execution:{...execution,command:absolute}}}}},dependencies:[]},projected=projectSnapshotExecutionV1(withAbsolute as never,{live,source}) as any;
 expect(literalCommandTokensV1(projected.projects.app.targets.build.execution.command)[1]).toBe(slash(join(live,fixture.process.driver)));
 expect(graph.projects.app.targets.build.execution.env.SEMIO_PLUGIN_CATALOG).toBe(catalog);
});
