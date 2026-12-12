import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {createHash} from "node:crypto";
import ts from "typescript";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import rows from "./browser-successor-verify-vectors.json" with {type:"json"};
import schema from "./browser-successor-verify-vectors.schema.json" with {type:"json"};
const path="🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🪪️instance/✅️sourcing/🟦️.ts";
function patched(){let source=readFileSync(path,"utf8");const diff=readFileSync(new URL("./browser-successor-verify.patch",import.meta.url),"utf8").split("\n");let at=2;while(at<diff.length){if(!diff[at]!.startsWith("@@ ")){at++;continue;}at++;const before:string[]=[],after:string[]=[];while(at<diff.length&&!diff[at]!.startsWith("@@ ")){const line=diff[at++]!;if(line.startsWith(" ")){before.push(line.slice(1));after.push(line.slice(1));}else if(line.startsWith("-"))before.push(line.slice(1));else if(line.startsWith("+"))after.push(line.slice(1));else if(!line)break;}const old=before.join("\n");expect(source.split(old).length).toBe(2);source=source.replace(old,after.join("\n"));}return source;}
test("BIM successor instance binds roster, support, component, and extension bytes",async()=>{
 expect(new Ajv({strict:true}).compile(schema)(rows)).toBe(true);
 const tree=ts.createSourceFile("verify.ts",patched(),ts.ScriptTarget.Latest,true),node=tree.statements.find(n=>ts.isFunctionDeclaration(n)&&n.name?.text==="verifyServeInstanceV1")!,code=ts.transpileModule(node.getText(tree).replace(/^export /u,"")+";return verifyServeInstanceV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const row of rows){const combined=createHash("sha256").update("support"+"component").digest("hex"),source={variant:"bim",profile:"prototype",plugins:[{pluginId:"bim",artifactSha256:combined,sourceContentSha256:"x"}]},instance={variant:"bim",profile:"prototype",plugins:row.mode==="roster"?[]:[{pluginId:"bim",artifactSha256:"component",sourceContentSha256:"x"}]},ports={join,createHash,PREVIEW2_VENDOR_RELATIVE:"vendor",MODULE_SHARD_DIRECTORY:"shards",FONT_ASSET:"font",readActivationReceipt:()=>instance,artifactFiles:(path:string)=>new Map([["one",path]]),activationFilesDigest:async(map:Map<string,string>)=>{const values=[...map.values()];if(row.mode==="support"&&values.some(v=>v.startsWith("/installed/")))return "bad";if(row.mode==="extension"&&values.some(v=>v.startsWith("/extension-installed")))return "bad";return "support";},activationComponentDigestV1:async(path:string)=>row.mode==="source"&&path.startsWith("/source")||row.mode==="installed"&&path.startsWith("/installed")?"bad":"component"},run=new Function(...Object.keys(ports),code)(...Object.values(ports));let ok=true;
 try{await run({variant:"bim",profile:"prototype",modules:"/installed",activation:"/activation",extensions:"/extension-installed"},{sourceModuleRoot:"/source",sourceExtensionsRoot:"/extension-source",sourceReceipt:source,directoryName:()=> "bim",fontAsset:"/font"});}catch{ok=false;}
 expect(ok,row.mode).toBe(row.ok);expect(ok).toBe(Boolean((db.query("select ?1 = 'ok' as allowed").get(row.mode) as any).allowed));
 }}finally{db.close();}
});

