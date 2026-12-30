import{expect,test}from"bun:test";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{remoteCacheEvidenceV1}from"../../⌨️command/🟦️.ts";
import cases from"./🔣️cases.json"with{type:"json"};

test("the TypeScript command prints a server answer as the shared cases say",async()=>{
 const root=mkdtempSync(join(tmpdir(),"evidence-"));let body="";
 const server=Bun.serve({port:0,hostname:"127.0.0.1",fetch:request=>new URL(request.url).pathname==="/evidence"?new Response(body,{headers:{"content-type":"application/json"}}):new Response(null,{status:404})});
 try{
  for(const row of cases.answers){
   body=row.body;
   const printed=await remoteCacheEvidenceV1(["list"],{root,environment:{SEMIO_REMOTE_CACHE_ENDPOINT:"http://127.0.0.1:"+server.port},signal:new AbortController().signal,progress:async()=>{},write:()=>{},tools:async()=>[]}).then(result=>JSON.stringify(result,null,2)+"\n",()=>null);
   expect(printed,row.name).toBe(row.output);
  }
 }finally{server.stop(true);rmSync(root,{recursive:true,force:true});}
});
