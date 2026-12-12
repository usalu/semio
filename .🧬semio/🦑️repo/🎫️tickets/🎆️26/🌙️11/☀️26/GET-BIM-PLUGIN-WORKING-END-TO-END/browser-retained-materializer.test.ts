import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import ts from "typescript";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import rows from "./browser-retained-materializer-vectors.json" with {type:"json"};
import schema from "./browser-retained-materializer-vectors.schema.json" with {type:"json"};
const path="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts";
function patched(){let source=readFileSync(path,"utf8");const diff=readFileSync(new URL("./browser-retained-materializer.patch",import.meta.url),"utf8").split("\n");let at=2;while(at<diff.length){if(!diff[at]!.startsWith("@@ ")){at++;continue;}at++;const before:string[]=[],after:string[]=[];while(at<diff.length&&!diff[at]!.startsWith("@@ ")){const line=diff[at++]!;if(line.startsWith(" ")){before.push(line.slice(1));after.push(line.slice(1));}else if(line.startsWith("-"))before.push(line.slice(1));else if(line.startsWith("+"))after.push(line.slice(1));else if(!line)break;}const old=before.join("\n");expect(source.split(old).length).toBe(2);source=source.replace(old,after.join("\n"));}return source;}
test("retained materializer root requires the exact live singleton source",()=>{
 expect(new Ajv({strict:true}).compile(schema)(rows)).toBe(true);
 const tree=ts.createSourceFile("materializer.ts",patched(),ts.ScriptTarget.Latest,true),node=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="componentBrowserProductsRootV1")!;
 const code=ts.transpileModule(node.getText(tree).replace(/^export /u,"")+";return componentBrowserProductsRootV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const db=new Database(":memory:");
 try{for(const row of rows){const target={pluginId:"bim",packageName:"pkg",cratePath:"hub/bim"},invocation={capabilities:{}},control={},source={},work:any={repoRoot:"/repo",invocation,control,target,retainedBrowserSource:source,retainedBrowserModel:{},memory:{},deliverable:{wasm:"/model/component"}};if(row.mutation==="mixed")work.preparedCut={};
 const ports={join,readNativeCallerAuthorityV1:()=>({original:{buildMode:row.mutation==="mode"?"release":"prototype"}}),sameCallerCheckoutV1:()=>row.mutation!=="foreign",requireRetainedBrowserAdmissionV1:()=>{},requireRetainedBrowserModelV1:()=>({source,model:{component:"/model/component",intent:{pluginId:"bim",cratePath:"hub/bim"}}}),requireRetainedBrowserSourceV1:()=>{if(row.mutation==="expired")throw Error("expired");return {sourceDigest:"a".repeat(64)};},requireRetainedBrowserSourcePlanV1:()=>({passes:[{packages:[{name:row.mutation==="package"?"wrong":"pkg",manifest:row.mutation==="manifest"?"/wrong":"/repo/hub/bim/Cargo.toml"}]}],jobs:row.mutation==="job"?[{}]:[],stageAfter:{}}),builtPluginModulesRootIn:(_r:any,_m:any,cut:any)=>cut?"cut:"+cut.sourceDigest:"global",requirePreparedComponentCutDeclarationV1:()=>{throw Error("wrong branch");}};
 const run=new Function(...Object.keys(ports),code)(...Object.values(ports));let result;try{result=run(work);}catch{}const actual=typeof result==="string";expect(actual,row.name).toBe(row.allowed);expect(actual).toBe(Boolean((db.query("select ?1 = 'none' as allowed").get(row.mutation) as any).allowed));if(actual)expect(result).toBe("cut:"+"a".repeat(64));
 }}finally{db.close();}
});

