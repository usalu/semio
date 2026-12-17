import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,lstatSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {observeEmptyDirectoryPlaceholderV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📤️republish/📸️evidence.ts";

test("only the exact empty published placeholder can be observed",()=>{
 const generated=join(import.meta.dir,"🗑️generated");mkdirSync(generated,{recursive:true});const parent=mkdtempSync(join(generated,"mr-")),folder=join(parent,"r"),db=new Database(":memory:");
 try{mkdirSync(folder);mkdirSync(join(folder,"m"));mkdirSync(join(folder,"v"));const volume=lstatSync(join(folder,"v"));const underlying={dev:String(volume.dev),ino:String(volume.ino),mode:volume.mode};const anchor={version:1,kind:"directory-partition",filesystemBytes:33554432,maximumPhysicalBytes:34603008,underlying,caseFold:"insensitive"};writeFileSync(join(folder,"fixed.dir"),JSON.stringify(anchor)+"\n");const backing=lstatSync(join(folder,"fixed.dir"));writeFileSync(join(folder,"image.json"),JSON.stringify({version:1,platform:process.platform,dev:backing.dev,ino:backing.ino,size:backing.size,filesystemBytes:anchor.filesystemBytes,maximumPhysicalBytes:anchor.maximumPhysicalBytes,mountDirectory:underlying}));
  for(const [name,mutate] of [["empty",false],["nonempty",true]] as const){if(mutate)writeFileSync(join(folder,"m","foreign"),"x");let accepted=true;try{observeEmptyDirectoryPlaceholderV1(folder);}catch(error){if(!mutate)throw error;accepted=false;}const oracle=db.query("SELECT ?1=0 AS accepted").get(mutate?1:0) as {accepted:number};expect(accepted,name).toBe(Boolean(oracle.accepted));}
 }finally{db.close();rmSync(parent,{recursive:true,force:true});}
});
