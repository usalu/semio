import {Database} from "bun:sqlite";
import {strict as assert} from "node:assert";
import {mkdirSync,mkdtempSync,writeFileSync,rmSync,readFileSync} from "node:fs";
import {join,resolve} from "node:path";
const {captureCheckoutSnapshotV1,verifyCheckoutSnapshotV1}=await import(join(process.cwd(),"🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"));
const base=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END","🗑️generated"),tmp=mkdtempSync(join(base,"s-")),workspace=join(tmp,"w"),dir=join(workspace,"a"),name=".x.set-1798575173456-000000-g1-m07";
mkdirSync(dir,{recursive:true});
for(const [n,v] of [["x","final"],[".intentional","dot"],[name,"ephemeral"]])writeFileSync(join(dir,n),v);
const db=new Database(":memory:");db.run("create table selected(name text primary key, bytes text)");db.run("insert into selected values (?,?),(?,?)",["x","final",".intentional","dot"]);
const count=new Map();let removed=false;
try{
 const capture=await captureCheckoutSnapshotV1({workspace,state:join(tmp,"state"),environment:{SEMIO_LAND_CACHE:join(base,"c"),SEMIO_LANGUAGE:"en"},entries:["a"],retention:{minimumFreeBytes:0},observation:{settleMilliseconds:0,rounds:3},readOnly:false,signal:new AbortController().signal,settle:false,afterCopy:async p=>{count.set(p,(count.get(p)??0)+1);if(p===join(dir,name)&&!removed){removed=true;rmSync(p);}}});
 const rows=db.query("select name, bytes from selected order by name").all();
 for(const r of rows)assert.equal(readFileSync(join(capture.root,"a",r.name),"utf8"),r.bytes);
 assert.equal(removed,true);assert.equal(count.get(join(dir,"x")),1);assert.equal(count.get(join(dir,".intentional")),1);
 let checked=await verifyCheckoutSnapshotV1(capture.root,{strictLinks:true});assert.equal(checked.ok,true);assert.deepEqual(checked.extra,[]);
 writeFileSync(join(capture.root,"a",name),"injected");checked=await verifyCheckoutSnapshotV1(capture.root,{strictLinks:true});assert.deepEqual(checked.extra,["a/"+name]);
 writeFileSync(join(dir,name),"authored");const authored=await captureCheckoutSnapshotV1({workspace,state:join(tmp,"other"),environment:{SEMIO_LAND_CACHE:join(base,"c"),SEMIO_LANGUAGE:"en"},entries:["a"],retention:{minimumFreeBytes:0},observation:{settleMilliseconds:0,rounds:3},readOnly:false,signal:new AbortController().signal,settle:false});assert.equal(readFileSync(join(authored.root,"a",name),"utf8"),"authored");console.log(JSON.stringify({attempts:capture.attempts,retainedCopies:count.get(join(dir,"x")),dotCopies:count.get(join(dir,".intentional")),extra:checked.extra,authored:"preserved"}));
}finally{db.close();rmSync(tmp,{recursive:true,force:true});}
