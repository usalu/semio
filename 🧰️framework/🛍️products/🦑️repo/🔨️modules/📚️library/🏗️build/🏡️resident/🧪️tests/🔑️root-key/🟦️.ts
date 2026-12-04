import {expect,test} from "bun:test";
import {chmodSync,mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {openServiceKeyV1,readServiceKeyV1} from "../../📨️protocol/📍️endpoint/🟨️.mjs";
import rows from "../🧫️fixtures/root-key.json" with {type:"json"};

for(const row of rows)test(row.name,()=>{
 if("posix" in row&&process.platform==="win32")return;
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"repo-key-"));
 const directory=join(root,"authority"),target=join(root,"physical");
 const kind="kind" in row?row.kind:undefined,key=join(directory,"key"),length=row.bytes??32;
 const mode=row.mode??0o600;
 try{
  mkdirSync(kind==="symlinkDirectory"?target:directory,{mode:0o700});
  if(kind==="symlinkDirectory"){
   try{symlinkSync(target,directory,"junction");}catch(error){if(process.platform==="win32"&&(error as NodeJS.ErrnoException).code==="EPERM")return;throw error;}
  }else if(row.directoryMode!==undefined)chmodSync(directory,row.directoryMode);
  if(kind==="symlink"){
   const separate=join(directory,"target");writeFileSync(separate,Buffer.alloc(32,90),{mode:0o600});
   try{symlinkSync(separate,key,"file");}catch(error){if(process.platform==="win32"&&(error as NodeJS.ErrnoException).code==="EPERM")return;throw error;}
  }else if(kind==="directory")mkdirSync(key);
  else if(kind!=="missing"){
   writeFileSync(key,Buffer.alloc(length,90),{mode});
   if(process.platform!=="win32")chmodSync(key,mode);
  }
  if(row.accepted)expect(readServiceKeyV1(key).equals(Buffer.alloc(length,90))).toBe(true);
  else expect(()=>readServiceKeyV1(key)).toThrow();
  if(kind==="missing"){
   const created=openServiceKeyV1(key);
   expect(created.length).toBe(32);
   expect(openServiceKeyV1(key).equals(created)).toBe(true);
  }else if(!row.accepted)expect(()=>openServiceKeyV1(key)).toThrow();
 }finally{rmSync(root,{recursive:true,force:true});}
});
