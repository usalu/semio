import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
import ts from "typescript";
const file="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts",tree=ts.createSourceFile(file,readFileSync(file,"utf8"),ts.ScriptTarget.Latest,true),node=tree.statements.find((row):row is ts.FunctionDeclaration=>ts.isFunctionDeclaration(row)&&row.name?.text==="unitCacheWrapperV1");
if(!node)throw Error("unit cache wrapper missing");
const js=ts.transpileModule(node.getText(tree).replace(/^export /u,"")+";return unitCacheWrapperV1",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
test("wrapper uses supplied environment for runtime, selection and release refusal",()=>{
 let fail=false; const reported:string[]=[];
 const fn=new Function("ensureUnitCacheShimV1","unitCacheRuntimeV1","unitCacheModeV1","unitCacheWrapperRefusalV1","requireReleaseUnitCacheV1",js)((_root:string,runtime:string,_a:unknown,_b:unknown,_c:unknown,_d:unknown,mode:string)=>{if(fail)throw Error("bad");return runtime+":"+mode;},(env:Record<string,string>)=>env.RUNTIME,(env:Record<string,string>)=>env.SEMIO_UNIT_CACHE_REMOTE==="off"?"local":"fleet",(s:string)=>s,(env:Record<string,string>,s:string)=>{if(env.SEMIO_BUILD_MODE==="release")throw Error(s);});
 const explicit={RUNTIME:"bound",SEMIO_UNIT_CACHE_REMOTE:"off",SEMIO_BUILD_MODE:"release"};
 expect(fn("root",(s:string)=>reported.push(s),explicit)).toBe("bound:local");
 fail=true;expect(()=>fn("root",(s:string)=>reported.push(s),explicit)).toThrow("bad");
 expect(fn("root",(s:string)=>reported.push(s),{...explicit,SEMIO_BUILD_MODE:"prototype"})).toBeUndefined();expect(reported).toEqual(["bad"]);
});
