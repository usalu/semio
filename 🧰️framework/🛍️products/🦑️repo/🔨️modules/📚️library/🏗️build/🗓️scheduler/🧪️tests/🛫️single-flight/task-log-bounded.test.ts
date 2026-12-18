import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,readFileSync,readSync,rmSync,writeFileSync,appendFileSync} from "node:fs";
import {join} from "node:path";
import fixture from "./task-log-bounded.json" with {type:"json"};
import policy from "../../../🧭️invocation/🗓️schedule/📜️task-log/🧬️schema/🔣️.json" with {type:"json"};
import {followTaskLogV1} from "../../../🧭️invocation/🗓️schedule/📜️task-log/🟦️.ts";
const base=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/🗑️generated");
test("follower display bounds long lines and preserves UTF-8 and the authored log",()=>{
 mkdirSync(base,{recursive:true});const area=mkdtempSync(join(base,"task-log-")),db=new Database(":memory:");
 try{for(const row of fixture.cases){const file=join(area,row.id),text=row.unit.repeat(row.count)+row.extra+"\nnext\n";writeFileSync(file,text);const lines:string[]=[],follow=followTaskLogV1(file,4,undefined,(fd,buf,length,at)=>readSync(fd,buf,0,Math.min(length,7),at));follow.read(line=>lines.push(line));follow.flush(line=>lines.push(line));const expected=row.unit.repeat(row.count)+(row.truncated?policy.const.truncationMarker:"");expect(lines,[row.id]).toEqual([expected,"next"]);expect(follow.tail()).toBe(expected+"\nnext");expect(readFileSync(file,"utf8")).toBe(text);const oracle=db.query("select case when length(cast(rtrim(?1,char(13)) as blob))>?2 then substr(?1,1,?3)||?4 else rtrim(?1,char(13)) end value").get(row.unit.repeat(row.count)+row.extra,policy.const.maximumLineBytes,row.count,policy.const.truncationMarker) as {value:string};expect(lines[0]).toBe(oracle.value);const actual=(db.query("select length(cast(? as blob)) n").get(lines[0]) as {n:number}).n;expect(actual).toBeLessThanOrEqual(policy.const.maximumLineBytes+Buffer.byteLength(policy.const.truncationMarker));}}
 finally{db.close();rmSync(area,{recursive:true,force:true});}
});
test("oversized partial line is bounded across polls until it completes",()=>{
 mkdirSync(base,{recursive:true});const area=mkdtempSync(join(base,"task-partial-")),file=join(area,"log"),lines:string[]=[];
 try{writeFileSync(file,"😀".repeat(40000));const follow=followTaskLogV1(file,2);follow.read(line=>lines.push(line));expect(lines).toEqual([]);appendFileSync(file,"x\nok\n");follow.read(line=>lines.push(line));expect(lines).toEqual(["😀".repeat(4096)+policy.const.truncationMarker,"ok"]);expect(follow.tail()).toBe(lines.join("\n"));}
 finally{rmSync(area,{recursive:true,force:true});}
});
