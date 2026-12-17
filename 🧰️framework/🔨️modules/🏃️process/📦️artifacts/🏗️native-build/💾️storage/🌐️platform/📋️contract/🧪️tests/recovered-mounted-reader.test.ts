import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import rows from "./recovered-mounted-reader.json" with {type:"json"};

const source=ts.createSourceFile("platform.ts",readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
const owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withNativePlatformRecoveredMountedChildV1");
if(!owner)throw Error("Actual recovered mounted reader dispatch required");
const script=ts.transpileModule(owner.getText(source).replace(/^export /u,"")+";return withNativePlatformRecoveredMountedChildV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;

test.each(rows)("$name", async row=>{
 const parent={},child={},control={},readerControl={},options={directory:"/issued/sibling",control};
 const events:string[]=[],platformChildren=new WeakMap<object,object>();
 const ports={
  checkResourceLeaseControl:(requested:object)=>expect(requested).toBe(control),
  requireNativePlatformImageV1:(image:object,requested:object)=>expect([image,requested]).toEqual([parent,control]),
  nativePlatformImageBackendV1:()=>row.backend,
  nativeStorageOperationsV1:()=>row.available?{withRecoveredMountedChild:async(owner:object,input:{directory:string},read:(child:object,actual:object)=>Promise<string>)=>{
   expect(owner).toBe(parent);expect(input.directory).toBe(options.directory);events.push("issued-read");
   try{return await read(child,readerControl);}finally{
    expect(platformChildren.get(child)).toBeUndefined();events.push("reader-closed");
   }
  }}:{},
  registerNativePlatformImageV1:(image:object,input:{control:object},backend:string)=>{
   expect(image).toBe(child);expect(input.control).toBe(readerControl);expect(backend).toBe("mounted-image");
   events.push("mounted-registration");return image;
  },
  platformChildren,
 };
 const run=new Function(...Object.keys(ports),script)(...Object.values(ports));
 const db=new Database(":memory:");
 try{
  const oracle=db.query("select ?1='directory-partition' and ?2=1 as accepted").get(row.backend,Number(row.available)) as {accepted:number};
  expect(Boolean(oracle.accepted)).toBe(row.accepted);
  const request=Promise.resolve().then(()=>run(parent,options,async(image:object,actual:object)=>{
   expect(image).toBe(child);expect(actual).toBe(readerControl);expect(platformChildren.get(child)).toBe(parent);
   events.push("read");return "complete";
  }));
  if(row.accepted)await expect(request).resolves.toBe("complete");
  else await expect(request).rejects.toThrow("Actual recovered mounted child reader required");
  expect(events).toEqual(row.accepted?["issued-read","mounted-registration","read","reader-closed"]:[]);
 }finally{db.close();}
});

test("the real directory backend advertises mounted custody only on Darwin",async()=>{
 const {directoryPartitionStorageOperationsV1:operations}=await import("../../../🔌️backends/📁️directory-partition/🟦️.ts");
 const expected=process.platform==="darwin"?"function":"undefined";
 expect(typeof operations.withFundedMountedChild).toBe(expected);
 expect(typeof operations.withRecoveredMountedChild).toBe(expected);
});
