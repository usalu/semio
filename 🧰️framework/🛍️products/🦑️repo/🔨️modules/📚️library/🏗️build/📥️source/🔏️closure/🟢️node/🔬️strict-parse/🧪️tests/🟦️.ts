/** 🔬️ Contract: a file enters a sealed tree only when the sealed Node loader can compile it. Language-agnostic vectors are checked against the loader's own parse path and against an independent oracle (the TypeScript compiler's transpiler with JavaScriptCore's module parser); bun's own module loader imports a repeated import binding without complaint, which is why the check exists.
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import Ajv from"ajv";
import ts from"typescript";
import vm from"node:vm";
import contract from"../🔣️.json"with{type:"json"};
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import vectors from"./🧫️cases.json"with{type:"json"};
import{strictParseProgramV1,strictParseProgressTextV1,strictParseRowsV1}from"../🟦️.ts";
import{buildSourceClosureNodeLoaderV1,buildSourceClosureNodeStdinLoaderV1,sourceClosureNodeModuleTextV1}from"../../🟨️.mjs";
import closureSchema from"../../../🧬️schema/🔣️.json"with{type:"json"};
import{mkdirSync,mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{pathToFileURL}from"node:url";
import{TranspilerV1}from"../../../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🔬️source/🟦️.ts";

const files=vectors.cases.map(row=>({path:row.path,bytes:()=>Buffer.from(row.source)}));
const oracle=(path:string,source:string):boolean=>{
 let code=source;
 if(/\.[cm]?tsx?$/u.test(path)){const out=ts.transpileModule(source,{fileName:path,reportDiagnostics:true,compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext,jsx:ts.JsxEmit.ReactJSX,verbatimModuleSyntax:true}});if((out.diagnostics??[]).length>0)return false;code=out.outputText;}
 try{new (vm as unknown as{SourceTextModule:new(code:string)=>unknown}).SourceTextModule(code);return true;}catch{return false;}
};

test("the contract is valid against its schema (independent validator)",()=>{
 const validate=new Ajv({strict:false}).compile(schema);
 expect(validate(contract),JSON.stringify(validate.errors)).toBe(true);
 expect(validate({...contract,arguments:["--input-type=module"]})).toBe(false);
});

test("every vector gets the verdict of the sealed Node loader, located and told in English then German",async()=>{
 const result=await strictParseRowsV1("/workspace",files,{languages:["en","de"]});
 expect(result.failure).toBeUndefined();
 for(const row of vectors.cases){
  const found=result.rows.find(item=>item.path===row.path);
  expect(found!==undefined,row.id).toBe(row.refused);
  if(!found)continue;
  const[en,de]=found.message.split("\n");
  expect(en,row.id).toContain(row.message!);expect(en,row.id).toContain("sealed Node loader");expect(de,row.id).toContain("versiegelte Node-Lader");expect(de,row.id).toContain(row.message!);
  if(row.line!==undefined)expect(found.line,row.id).toBe(row.line);
 }
},60_000);

test("an independent oracle (TypeScript transpiler, JavaScriptCore module parser) reaches the same verdicts",async()=>{
 const result=await strictParseRowsV1("/workspace",files,{languages:["en"]});
 for(const row of vectors.cases)expect(oracle(row.path,row.source),row.id).toBe(!result.rows.some(item=>item.path===row.path));
},60_000);

test("bun's own module loader imports a repeated import binding and a decorator, and its transpiler admits the decorator: the reason this check exists",async()=>{
 const root=mkdtempSync(join(tmpdir(),"strict-parse-"));
 try{
  for(const[path,text]of[...Object.entries(vectors.modules),...vectors.cases.filter(item=>item.bunAdmits).map(item=>[item.path,item.source] as const)]){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}
  for(const row of vectors.cases.filter(item=>item.bunAdmits)){
   expect(Object.keys(await import(pathToFileURL(join(root,row.path)).href)).length,row.id).toBeGreaterThan(0);
   expect(oracle(row.path,row.source),row.id).toBe(false);
  }
  for(const row of vectors.cases.filter(item=>item.bunSyntaxAdmits))expect(new TranspilerV1({loader:"ts",target:"runtime"}).transformSync(row.source).length,row.id).toBeGreaterThan(0);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the loader and the check compile through one shared function",()=>{
 const shared=sourceClosureNodeModuleTextV1.toString();
 expect(buildSourceClosureNodeLoaderV1).toContain(shared);
 expect(buildSourceClosureNodeStdinLoaderV1(closureSchema.definitions.Policy.const)).toContain(shared);
 expect(strictParseProgramV1).toContain(shared);
 expect(sourceClosureNodeModuleTextV1("a.json","{}","file:///a.json",()=>{throw Error("not stripped");})).toBe("{}");
});

test("data files are never compiled, and a check that cannot run says so instead of admitting",async()=>{
 expect(await strictParseRowsV1("/workspace",[{path:"a.json",bytes:()=>Buffer.from("{")}],{languages:["en"],executable:"/absent/node"})).toEqual({rows:[]});
 const missing=await strictParseRowsV1("/workspace",files,{languages:["de"],executable:"/absent/node"});
 expect(missing.rows).toEqual([]);expect(missing.failure?.path).toBe("(strict-parse)");expect(missing.failure?.message).toContain("lief nicht");
});

test("JSX is not proven when the compiler image differs from its admitted marker",async()=>{
 const image=[{path:"tool/view.tsx",bytes:()=>Buffer.from("export const View=()=> <div/>;")}];
 const result=await strictParseRowsV1(process.cwd(),image,{languages:["en"],compilerMarker:"installed:typescript@0.0.0+wrong"});
 expect(result.rows).toEqual([]);expect(result.failure?.path).toBe("(strict-parse)");expect(result.failure?.message).toContain("compiler identity differs");
});

test("a check is cancelled with its signal and reports progress on long runs",async()=>{
 const stop=new AbortController(),running=strictParseRowsV1("/workspace",files,{languages:["en"],signal:stop.signal});
 stop.abort(Error("stopped"));
 await expect(running).rejects.toThrow("stopped");
 const many=Array.from({length:contract.progressEvery*2+1},(_,index)=>({path:"m/"+index+".ts",bytes:()=>Buffer.from("export const v:number="+index+";")})),seen:number[]=[];
 expect(await strictParseRowsV1("/workspace",many,{languages:["en"],progress:done=>seen.push(done)})).toEqual({rows:[]});
 expect(seen).toEqual([contract.progressEvery,contract.progressEvery*2]);
 expect(strictParseProgressTextV1(["en","de"],1,2)).toBe(contract.texts.progress.en.replace("{done}","1").replace("{total}","2")+" / "+contract.texts.progress.de.replace("{done}","1").replace("{total}","2"));
},60_000);
