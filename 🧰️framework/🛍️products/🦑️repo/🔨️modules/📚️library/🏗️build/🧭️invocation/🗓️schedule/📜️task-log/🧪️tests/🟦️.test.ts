import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,mkdirSync,rmSync,writeFileSync,readSync} from "node:fs";
import {join,resolve} from "node:path";
import fixture from "../../../../🗓️scheduler/🧪️tests/🛫️single-flight/task-log-stream.json" with {type:"json"};
import policy from "../🧬️schema/🔣️.json" with {type:"json"};
import {followTaskLogV1} from "../🟦️.ts";

test("bounded Unicode log replay preserves complete prefixes and later lines",()=>{
 const root=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🗑️generated");mkdirSync(root,{recursive:true});const directory=mkdtempSync(join(root,"log-")),db=new Database(":memory:");
 try{const source=fixture.line.repeat(fixture.repeat),path=join(directory,"out");writeFileSync(path,source+"\n"+fixture.tail);const emitted:string[]=[],lengths:number[]=[];const follower=followTaskLogV1(path,2,undefined,(fd,buffer,length,position)=>{lengths.push(length);return readSync(fd,buffer,0,length,position);});follower.read(line=>emitted.push(line));follower.flush(line=>emitted.push(line));const row=db.query("select cast(substr(cast(? as blob), 1, ?) as text) as prefix").get(source,policy.const.maximumLineBytes) as {prefix:string};expect(emitted).toEqual([row.prefix+policy.const.truncationMarker,fixture.tail]);expect(follower.tail()).toBe(emitted.join("\n"));expect(Math.max(...lengths)).toBeLessThanOrEqual(fixture.maximumReadBytes);expect(lengths.length).toBeGreaterThan(1);expect(emitted[0]).not.toContain("�");}finally{db.close();rmSync(directory,{recursive:true,force:true});}
});
