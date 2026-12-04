import {mkdir,mkdtemp,rm,symlink,utimes,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {readBoundedRecordV1} from "../../../../../../../🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🟦️.ts";
import {readBoundedRecordSetV1} from "../../../../../../../🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📁️current/🟦️.ts";
import vector from "../../../../../../../🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🧪️tests/📋️records.json";
const root=await mkdtemp("/records-"),target=join(root,"target");
try{
 await writeFile(target,vector.contents);
 for(const sample of vector.cases){
  const path=join(root,sample.name);
  if(sample.kind==="file"){await writeFile(path,vector.contents);await utimes(path,1,1);}
  if(sample.kind==="directory")await mkdir(path);
  if(sample.kind==="symlink")await symlink(target,path);
  const observed=await readBoundedRecordV1(path,sample.maximum,{physical:sample.physical,freshAfter:sample.freshAfter,signal:sample.cancelled?AbortSignal.abort():undefined});
  if(sample.accept?observed?.text!==vector.contents:observed!==undefined)throw Error(sample.name);
 }
 const batch=join(root,"batch");await mkdir(batch);
 for(const name of ["a","b","c"]){await mkdir(join(batch,name));await writeFile(join(batch,name,"status.json"),vector.contents);}
 const controller=new AbortController();
 const observed=await readBoundedRecordSetV1(batch,"status.json",31,value=>value,{signal:controller.signal,publish(){controller.abort();}});
 if(observed.length!==1||JSON.stringify(observed[0])!==vector.contents)throw Error("partial batch");
 console.log("SEMIO_LINUX_BOUNDED_RECORDS_PASS");
}finally{await rm(root,{recursive:true,force:true});}
