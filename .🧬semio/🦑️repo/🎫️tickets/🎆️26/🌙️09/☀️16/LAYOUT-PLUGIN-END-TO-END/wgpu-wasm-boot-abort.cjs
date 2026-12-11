const a=require("node:assert/strict"), f=require("fs"), t=require("typescript"), p=process.argv[2];
const tree=t.createSourceFile(p,f.readFileSync(p,"utf8"),t.ScriptTarget.Latest,true);
const fn=tree.statements.find(n=>t.isFunctionDeclaration(n)&&n.name?.text==="compileRendererModule");
const js=t.transpileModule(fn.getText(tree),{compilerOptions:{target:t.ScriptTarget.ES2022}}).outputText;
const compile=fetch=>new Function("fetch",js+"\nreturn compileRendererModule;")(fetch);
(async()=>{
 const controller=new AbortController(), reason=new DOMException("retired","AbortError");
 let seen;
 const live=compile((_url,options)=>{
   seen=options?.signal;
   return new Promise((_resolve,reject)=>controller.signal.addEventListener("abort",()=>reject(reason),{once:true}));
 })("https://example.invalid/renderer.wasm",controller.signal);
 controller.abort(reason);
 const error=await live.then(()=>undefined,error=>error);
 a.equal(error,reason,"retired fetch must not request the fallback");
 a.equal(seen,controller.signal);
 const broken=compile(async()=>{throw Error("transport fault");});
 a.equal(await broken("https://example.invalid/renderer.wasm",new AbortController().signal),undefined);
 console.log("boot abort reached renderer fetch; genuine failure still requested fallback");
})().catch(error=>{console.error(error);process.exitCode=1;});
