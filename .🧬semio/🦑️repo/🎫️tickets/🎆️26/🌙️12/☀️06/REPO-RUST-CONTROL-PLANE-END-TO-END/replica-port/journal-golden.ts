import {mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,relative} from "node:path";
import {appendEventsV1,formatHlcV1,type FleetEventV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";

const sha="a".repeat(64),other="b".repeat(64);
const put=(ms:number,counter:number,path:string,hash:string,bytes:number,executable:boolean,base:string|null):FleetEventV1=>({version:1,hlc:formatHlcV1({ms,counter},"alpha"),operation:"put",path,sha256:hash,bytes,executable,base});
const batches:FleetEventV1[][]=[
 [put(1788000000100,0,"a.txt",sha,3,false,null),put(1788000000100,1,"dir/ü \"q\".txt",other,10,true,null)],
 [{version:1,hlc:formatHlcV1({ms:1788000000200,counter:0},"alpha"),operation:"link",path:"l",target:"dir/a.txt",base:null},{version:1,hlc:formatHlcV1({ms:1788000000300,counter:0},"alpha"),operation:"delete",path:"a.txt",base:sha}]
];
const store=mkdtempSync(join(tmpdir(),"golden-"));
for(const batch of batches)await appendEventsV1(store,"alpha",batch);
const files:Record<string,string>={};
const walk=(directory:string):void=>{for(const entry of readdirSync(directory,{withFileTypes:true})){const path=join(directory,entry.name);if(entry.isDirectory())walk(path);else files[relative(store,path)]=readFileSync(path,"utf8");}};
walk(store);rmSync(store,{recursive:true,force:true});
writeFileSync(process.argv[2]!,JSON.stringify({origin:"alpha",batches,files},null,1)+"\n");
