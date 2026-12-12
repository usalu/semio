import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {join,basename} from "node:path";
import ts from "typescript";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import rows from "./browser-retained-model-vectors.json" with {type:"json"};
import schema from "./browser-retained-model-vectors.schema.json" with {type:"json"};
const path="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/👓️reading/🟦️.ts";
function patched(){return readFileSync(path,"utf8");}

test("retained model borrow binds source, evidence, scope and artifact lifetime",async()=>{
 expect(new Ajv({strict:true}).compile(schema)(rows)).toBe(true);
 const tree=ts.createSourceFile("model.ts",patched(),ts.ScriptTarget.Latest,true),nodes=tree.statements.filter(node=>ts.isVariableStatement(node)&&node.declarationList.declarations.some(item=>item.name.getText(tree)==="browserModels")||ts.isFunctionDeclaration(node)&&["requireRetainedBrowserModelV1","withRetainedBrowserModelV1"].includes(node.name?.text??""));
 const code=ts.transpileModule(nodes.map(n=>n.getText(tree).replace(/^export /u,"")).join("\n")+";return {requireRetainedBrowserModelV1,withRetainedBrowserModelV1};",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const row of rows){const source={},invocation={},control={signal:new AbortController().signal},intent={mode:"prototype",pluginId:"bim",cratePath:"hub/bim"},cut={sourceRoot:"/cut",sourceDigest:"a".repeat(64)},sources={sourceTreeDigest:row.mutation==="sources"?"wrong":"b".repeat(64),rows:[]};let checks=0,token:any;
 const ports={join,basename,TextDecoder,schema:{definitions:{Protocol:{const:{sources:"sources"}}}},publicationSchema:{definitions:{Protocol:{const:{maximumOutputBytes:1024}}}},readNativeCallerAuthorityV1:()=>({original:{}}),sameCallerCheckoutV1:()=>true,requireIssuedResourceControlRefinementV1:()=>{if(row.mutation==="control")throw Error("control");},requireRetainedBrowserSourceV1:()=>cut,readComponentModelIntentV1:()=>intent,componentStageTargetV1:()=>({pluginId:"bim",cratePath:"hub/bim",packageName:"pkg",packageId:"id"}),requireRetainedBrowserSourcePlanV1:()=>({passes:[{packages:[{name:row.mutation==="plan"?"wrong":"pkg",manifest:"/repo/hub/bim/Cargo.toml"}]}],jobs:[],stageAfter:{}}),sourceCutProductsRootV1:()=>"/products",withRepositoryCacheStoreV1:async(_w:any,_n:any,_i:any,_c:any,body:any)=>body({root:"/store",storage:{},control},control),withResolvedComponentModelV1:async(_r:any,_i:any,_s:any,body:any)=>body({},()=>{}),withRepositoryArtifactV1:async(_r:any,body:any)=>body({}),withRepositoryArtifactTaskV1:async(_r:any,_i:any,body:any)=>body({path:"/model",control}),readRetainedComponentModelV1:async()=>({root:"/model/generation",receipt:{packageId:row.mutation==="package"?"wrong":"id",sourceTreeDigest:"b".repeat(64)},recheck:async()=>{if(row.mutation==="recheck"&&++checks>1)throw Error("retired");}}),readArtifactBytesV1:async()=>new TextEncoder().encode("{}"),parseComponentSourcesV1:()=>sources,assertComponentCheckoutProvenanceV1:async()=>{if(row.mutation==="provenance")throw Error("source drift");}};
 const api=new Function(...Object.keys(ports),code)(...Object.values(ports));let accepted=true;try{await api.withRetainedBrowserModelV1("/repo",invocation,source,intent,control,async(value:any)=>{token=value;api.requireRetainedBrowserModelV1(value,row.mutation==="caller"?{}:invocation,control);});}catch{accepted=false;}
 expect(accepted,row.name).toBe(row.allowed);expect(accepted).toBe(Boolean((db.query("select ?1 = 'none' as allowed").get(row.mutation) as any).allowed));if(token)expect(()=>api.requireRetainedBrowserModelV1(token,invocation,control)).toThrow();
 }}finally{db.close();}
});

