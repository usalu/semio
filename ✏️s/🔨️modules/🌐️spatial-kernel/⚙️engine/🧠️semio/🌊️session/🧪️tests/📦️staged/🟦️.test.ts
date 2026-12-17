import{expect,test}from"bun:test";import Ajv from"ajv";import{mkdirSync,mkdtempSync,rmSync,writeFileSync}from"node:fs";import{tmpdir}from"node:os";import{dirname,join}from"node:path";
import{readStagedSpatialSessionV1,spatialSessionAliasV1}from"../../📦️staged/🟦️.ts";import declared from"../../🧬️schema/📦️wasm.json"with{type:"json"};import record from"../../🧬️schema/📦️store-record.json"with{type:"json"};import corpus from"./🔣️.json"with{type:"json"};
const sha="a".repeat(64),build=(row:typeof corpus.cases[number]&{absent?:boolean;raw?:string|null;entry?:Record<string,unknown>;present?:string[]})=>{const root=mkdtempSync(join(tmpdir(),"staged-spatial-")),path=join(root,declared.sourceOwner,".🧾️store","wasm.json"),entry=row.entry&&{...row.entry,sha256:row.entry.sha256==="@SHA@"?sha:row.entry.sha256};
 if(!row.absent){mkdirSync(dirname(path),{recursive:true});writeFileSync(path,row.raw??JSON.stringify({version:1,project:record.properties.project.const,target:"wasm",links:[],entries:[entry]}));}
 for(const name of row.present??[]){const file=join(root,String(row.entry?.path),name);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,"x");}return root;};
test("the staged spatial session owner accepts exactly the complete store record and refuses every other record with its reason",()=>{
 for(const row of corpus.cases){const root=build(row);try{
  if(row.accepted){const staged=readStagedSpatialSessionV1(root);expect(staged.entry,row.id).toBe(join(root,"pkg/a",declared.entry));expect(staged.packageName).toBe(declared.packageName);}
  else expect(()=>readStagedSpatialSessionV1(root),row.id).toThrow("spatial-session."+row.reason);
 }finally{rmSync(root,{recursive:true,force:true});}}
});
test("the record schema agrees with Ajv on every case that carries a parseable record",()=>{
 const ajv=new Ajv({strict:false}),validate=ajv.compile(record);
 for(const row of corpus.cases){if(row.absent||row.raw)continue;const value={version:1,project:record.properties.project.const,target:"wasm",links:[],entries:[{...row.entry,sha256:row.entry?.sha256==="@SHA@"?sha:row.entry?.sha256}]};const ajvOk=validate(value);
  const root=build(row);try{let ours=true;try{readStagedSpatialSessionV1(root);}catch(error){ours=!/store-record-invalid/u.test((error as Error).message);}
   expect(ours,row.id).toBe(row.id==="escapes-root"||row.id==="absolute-path"?false:ajvOk);}finally{rmSync(root,{recursive:true,force:true});}}
});
test("the alias maps exactly the session package specifier to the staged entry",()=>{
 const root=build(corpus.cases[0]!);try{const[alias]=spatialSessionAliasV1(root);expect(alias!.find.test(declared.packageName)).toBe(true);expect(alias!.find.test(declared.packageName+"/x")).toBe(false);expect(alias!.replacement).toBe(join(root,"pkg/a",declared.entry));}finally{rmSync(root,{recursive:true,force:true});}
});
