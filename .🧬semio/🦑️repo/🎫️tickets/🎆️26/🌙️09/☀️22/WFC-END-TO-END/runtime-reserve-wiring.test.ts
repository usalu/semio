import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import ts from "typescript";
import {readFileSync} from "node:fs";
import {dirname} from "node:path";
import {nativeBuildStorageFloorV1,NativeBuildReserveShortfallV1,runtimeLaneShortfallDeviceV1,measureWriteMountsV1,scopedMountHeadroomV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🟦️.ts";

const relative="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts";
function probe(source:string):unknown{
 const ast=ts.createSourceFile("pass.ts",source,ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);let callback:ts.ArrowFunction|undefined;
 function visit(node:ts.Node){if(ts.isVariableDeclaration(node)&&node.name.getText(ast)==="storageCheck"&&node.initializer&&ts.isCallExpression(node.initializer)){const arg=node.initializer.arguments[0];if(arg&&ts.isArrowFunction(arg))callback=arg;}ts.forEachChild(node,visit);}visit(ast);if(!callback)throw Error("production storage callback missing");
 const js=ts.transpileModule("const callback = "+callback.getText(ast)+";",{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText;
 let stopped:unknown;const globals={stopped:false,child:{exitCode:null,signalCode:null},nativeBuildStorageFloorV1,observedStorageBytes:()=>3,reserveBytes:4,hostBytes:()=>8,mountHeadroom:()=>3,compilerMounts:["/host/image/m/lane"],statfsBytes:()=>3,storageRoot:"/host/image/m",generation:{build:"/host/image/m/lane",kind:"warm"},options:{shared:{build:"/host/image/m/lane"}},stageWriters:0,replayEffectsStarted:false,process:{platform:"darwin"},statSync:(p:string)=>({dev:p==="/host/image"?"host":"lane"}),dirname,measureWriteMountsV1,availableOn:()=>3,scopedMountHeadroomV1,runtimeLaneShortfallDeviceV1,NativeBuildReserveShortfallV1,stop:(error:unknown)=>{stopped=error}};
 const names=Object.keys(globals),values=Object.values(globals);new Function(...names,js+"\ncallback();")(...values);return stopped;
}
test("real watchdog attributes a uniquely limiting lane to the measured host",()=>{
 const live=readFileSync(relative,"utf8"),old=live.replaceAll("hostDevice=process.platform===\"darwin\"?String(statSync(dirname(storageRoot)).dev):undefined","hostDevice=undefined"),db=new Database(":memory:");
 try{expect(old).not.toBe(live);const expected=db.query("SELECT CASE WHEN ?1 != ?2 AND ?3 >= ?4 AND ?5 < ?4 THEN ?2 END AS lane").get("host","lane",8,4,3) as {lane:string};const before=probe(old) as NativeBuildReserveShortfallV1,after=probe(live) as NativeBuildReserveShortfallV1;expect(before.laneDevice).toBeUndefined();expect(after.laneDevice).toBe(expected.lane);expect(after.availableBytes).toBe(3);expect(after.reserveBytes).toBe(4);}finally{db.close();}
});
