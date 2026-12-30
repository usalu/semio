import{expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{resolveRemoteCacheV1}from"../../🛰️fleet/🟦️.ts";
import fixture from"./🔣️cases.json"with{type:"json"};

test("the TypeScript resolver agrees with the shared resolution cases",()=>{
 for(const row of fixture.resolutions){
  const root=mkdtempSync(join(tmpdir(),"client-"));
  try{
   if(row.copy){mkdirSync(join(root,".cache","f"),{recursive:true});writeFileSync(join(root,".cache","f","cache-facts.json"),JSON.stringify({...row.copy,fetchedAtMs:Date.now(),checkedAtMs:Date.now()}));}
   const found=resolveRemoteCacheV1(row.environment as Record<string,string>,{root});
   if(row.expect===null){expect(found,row.name).toBeUndefined();continue;}
   const{unidentified:_,...expected}=row.expect!;
   expect({endpoint:found!.contract.endpoint,endpointFrom:found!.endpointFrom,tokenFrom:found!.tokenFrom,instance:found!.contract.instance,instanceFrom:found!.instanceFrom,instanceRefused:found!.instanceRefused,generation:found!.generation},row.name).toEqual(expected);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});
