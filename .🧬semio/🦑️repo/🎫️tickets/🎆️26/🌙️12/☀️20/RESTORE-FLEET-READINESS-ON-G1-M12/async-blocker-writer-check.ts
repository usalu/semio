import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const root=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/📣️blocker-report"),generated=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-READINESS-ON-G1-M12/🗑️generated");
const {readyBlockerWriterV1}=await import(pathToFileURL(join(root,"🟦️.ts")).href),{claimFilesV1}=await import(pathToFileURL(resolve("🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/🟦️.ts")).href);
const cases=JSON.parse(readFileSync(join(root,"🧪️tests/async-writer.json"),"utf8")),db=new Database(":memory:"),scratch=mkdtempSync(join(generated,"async-writer-"));
try{
 const sql=db.query("SELECT json_extract(value,'$.origin') AS origin FROM json_each(?1) WHERE ?2=json_extract(value,'$.path') OR substr(?2,1,length(json_extract(value,'$.path'))+1)=json_extract(value,'$.path')||'/' OR substr(json_extract(value,'$.path'),1,length(?2)+1)=?2||'/' ORDER BY CAST(key AS INTEGER) LIMIT 1");
 for(const row of cases){const expected=(sql.get(JSON.stringify(row.claims),row.file) as {origin:string}|null)?.origin??null,actual=await readyBlockerWriterV1("unused",row.file,{read:async()=>row.claims});console.log(JSON.stringify({name:row.name,expected,actual:actual??null}));if(expected!==row.expected||(actual??null)!==expected)throw Error(`mismatch ${row.name}`);}
 const controller=new AbortController(),reason=Error("cancelled"),never=new Promise<never>(()=>{}),pending=readyBlockerWriterV1("unused","a",{signal:controller.signal,read:()=>never});
 if(await Promise.race([new Promise<string>(resolve=>setTimeout(()=>resolve("tick"),0)),pending.then(()=>"settled")])!=="tick")throw Error("event loop did not advance");
 controller.abort(reason);try{await pending;throw Error("cancellation ignored");}catch(error){if(error!==reason)throw error;}
 const store=join(scratch,"store"),directory=join(store,"v1","origins","g1-m09","claims");mkdirSync(directory,{recursive:true});
 const verdict=claimFilesV1({write:directory,read:[directory]},{agent:"test",paths:["a/b"]});if(!verdict[0]?.granted)throw Error("fixture claim refused");
 const actual=await readyBlockerWriterV1(store,"a/b/c");if(actual!=="g1-m09")throw Error(`real claim lookup returned ${actual}`);
 console.log("event loop, cancellation and real claim scan passed");
}finally{db.close();rmSync(scratch,{recursive:true,force:true});}
