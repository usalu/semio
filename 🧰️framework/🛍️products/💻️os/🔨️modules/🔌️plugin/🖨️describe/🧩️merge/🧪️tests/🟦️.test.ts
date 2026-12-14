import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {isDeepStrictEqual} from "node:util";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import ts from "typescript";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import roster from "./🔣️.json" with {type:"json"};
import {combineComponentDescriptorPairsV1,combinePreparedDescriptorV1,combineRetainedDescriptorV1} from "../🟦️.ts";
import {decodeDescriptorPairBytesV1,verifySemanticDescriptorPairBytesV1} from "../../../📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";
import {encodePackValue,packValueToExactJson} from "../../../../../../../🔨️modules/🎁️packs/🟦️.ts";

test("exact descriptor roster partitions apps and rejects missing, duplicate and changed metadata",()=>{
 expect(new Ajv().validate(schema,roster)).toBe(true);
 const source=readFileSync(new URL("../🧩️core/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("merge.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="mergeDescriptorRowsV1");
 expect(node).toBeDefined();
 const code=ts.transpileModule(node!.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,merge=new Function("isDeepStrictEqual",code+";return mergeDescriptorRowsV1")(isDeepStrictEqual);
 const row=(id:string,apps:string[],fileTypes:string[],panels:string[])=>({descriptorVersion:1,packageId:"semio:example",role:"plugin",manifest:{pluginId:"example",version:"1",apps:apps.map(id=>({id}))},components:[{id,apps}],contributions:{fileTypes,panels,commands:[]},execution:"isolated"});
 const rows=[row("first",["one","two"],["a","b"],["x","x"]),row("second",["three"],["b","c"],["y"])],db=new Database(":memory:");
 try{
  const actual=merge(roster,rows),oracle=db.query("select distinct value from json_each(?) order by value").all(JSON.stringify(actual.manifest.apps.map((app:{id:string})=>app.id))) as {value:string}[];
  expect(merge(roster,[rows[0],{...rows[1],manifest:{...rows[1]!.manifest,capabilities:[]}}]).manifest.capabilities).toEqual([]);
  expect(()=>merge(roster,[rows[0],{...rows[1],manifest:{...rows[1]!.manifest,capabilities:null}}])).toThrow();
  expect(oracle.map(row=>row.value)).toEqual(["one","three","two"]);expect(actual.contributions.fileTypes).toEqual(["a","b","c"]);expect(actual.contributions.panels).toEqual(["x","x","y"]);
  expect(()=>merge(roster,rows.slice(0,1))).toThrow();expect(()=>merge(roster,[rows[0],row("second",["two"],["c"],["y"])] )).toThrow();
  expect(()=>merge(roster,[rows[0],{...rows[1],execution:"linked"}])).toThrow();expect(()=>merge(roster,[rows[0],{...rows[1],contributions:{...rows[1]!.contributions,commands:["tampered"]}}])).toThrow();
 }finally{db.close();}
});

test("canonical descriptor pairs survive a partition and corrupted pairs or forged custody are refused",async()=>{
 const root="🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component",json=readFileSync(root+"/🔣️.json"),pack=readFileSync(root+"/🛂️.descriptor.semio"),original=decodeDescriptorPairBytesV1(json,pack).packed as any;
 const source=readFileSync(new URL("../🧩️core/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("merge.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="mergeDescriptorRowsV1")!,code=ts.transpileModule(node.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,merge=new Function("isDeepStrictEqual",code+";return mergeDescriptorRowsV1")(isDeepStrictEqual);
 const parts=original.components.map((component:any,index:number)=>{const apps=original.manifest.apps.filter((app:any)=>component.apps.includes(app.id)),capabilities=original.manifest.capabilities.filter((cap:any)=>!component.apps.every((id:string)=>id.endsWith("#viewer"))||cap.rights!=="write");return {...original,manifest:{...original.manifest,apps,capabilities},components:[component],contributions:{...original.contributions,fileTypes:index===0?original.contributions.fileTypes:[],panels:index===0?original.contributions.panels:[]}};});
 const exact={version:1,pluginId:original.manifest.pluginId,packageId:original.packageId,mode:"prototype",shards:original.components.map((component:any,index:number)=>({package:"package-"+index,manifest:"shard-"+index+"/Cargo.toml",component:component.id,apps:component.apps}))};
 const pairs=parts.map((part:any)=>{const packBytes=encodePackValue(part),jsonBytes=new TextEncoder().encode(JSON.stringify(packValueToExactJson(part)));expect(()=>verifySemanticDescriptorPairBytesV1(jsonBytes,packBytes)).not.toThrow();return {jsonBytes,packBytes};});
 expect(()=>merge(exact,parts.map((part:any,index:number)=>index===1?{...part,manifest:{...part.manifest,capabilities:[...part.manifest.capabilities,{artifact:"other",rights:"write",scope:"plugin"}]}}:part))).toThrow();
 const merged=merge(exact,parts),bytes=encodePackValue(merged),text=new TextEncoder().encode(JSON.stringify(packValueToExactJson(merged)));expect(()=>verifySemanticDescriptorPairBytesV1(text,bytes)).not.toThrow();expect(merged).toEqual(original);
 const combined=combineComponentDescriptorPairsV1(exact,pairs);expect(decodeDescriptorPairBytesV1(combined.jsonBytes,combined.packBytes).packed).toEqual(original);expect(()=>combineComponentDescriptorPairsV1(exact,pairs.slice(1))).toThrow();
 const broken=Uint8Array.from(bytes);broken[broken.length-1]^=1;expect(()=>verifySemanticDescriptorPairBytesV1(text,broken)).toThrow();
 expect(()=>combineComponentDescriptorPairsV1(exact,[{...pairs[0],packBytes:broken},...pairs.slice(1)])).toThrow();
 await expect(combineRetainedDescriptorV1(process.cwd(),{} as never,{} as never,{} as never,roster)).rejects.toThrow();
 await expect(combinePreparedDescriptorV1(process.cwd(),{} as never,{} as never,{} as never,roster)).rejects.toThrow();
});
