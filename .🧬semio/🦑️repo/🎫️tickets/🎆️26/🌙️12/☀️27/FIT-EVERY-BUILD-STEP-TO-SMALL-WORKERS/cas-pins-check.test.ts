import {expect,test} from "bun:test";
import {existsSync,readFileSync,readdirSync,statSync} from "node:fs";
import {hostname,userInfo} from "node:os";
import {join} from "node:path";

/** 📌️ Reads the pin files of the content store of this machine and names those the collector cannot judge; it changes nothing. */
test("the pin files of this machine are listed with what is wrong with them",()=>{
 const roots=[...new Set([process.env.SEMIO_CAS_ROOT,join(userInfo().homedir,".cache","semio","cas"),join(process.env.HOME??userInfo().homedir,".cache","semio","cas")].filter((root):root is string=>!!root))];
 for(const root of roots){
  const directory=join(root,"v1","p"),rows:unknown[]=[];let files=0;
  if(existsSync(directory))for(const name of readdirSync(directory)){
   if(!name.endsWith(".json")||name.startsWith("."))continue;
   files++;
   const wrong:string[]=[];let ageMinutes:number|null=null;
   try{
    ageMinutes=Math.round((Date.now()-statSync(join(directory,name)).mtimeMs)/60000);
    const pin=JSON.parse(readFileSync(join(directory,name),"utf8"));
    for(const key of ["pid","startMs"])if(!Number.isSafeInteger(pin?.[key])||pin[key]<1)wrong.push(key);
    if(!Number.isFinite(pin?.expiresAtMs))wrong.push("expiresAtMs");
    if(!Array.isArray(pin?.digests))wrong.push("digests");
   }catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT"){files--;continue;}wrong.push((error as NodeJS.ErrnoException).code??"broken JSON");}
   if(wrong.length)rows.push({name,wrong,ageMinutes});
  }
  console.log("CAS-PINS "+JSON.stringify({host:hostname(),root,store:existsSync(join(root,"v1")),files,invalid:rows}));
 }
 expect(roots.length).toBeGreaterThan(0);
});
