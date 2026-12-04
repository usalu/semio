import {test,expect} from "bun:test";
import {Writable} from "node:stream";
import {createSender} from "./nx-lifecycle-sender.cjs";

test("sender bounds pending bytes and reports overflow without blocking event callbacks",async()=>{
 const writes:string[]=[];let release:()=>void=()=>{};
 const stream=new Writable({write(chunk,_encoding,done){writes.push(String(chunk));release=done;}}),sender=createSender(stream,"run",200,1000);
 expect(sender.emit({kind:"start",task:"x"})).toBe(true);
 expect(sender.emit({kind:"start",task:"x".repeat(300)})).toBe(false);
 const finished=sender.finish();release();await new Promise(resolve=>setImmediate(resolve));release();expect(await finished).toBe(false);
 expect(writes.join("")).toContain('"loss":true');
});
test("sender stops a stalled drain within its deadline and reports loss",async()=>{
 const stream=new Writable({write(_chunk,_encoding,_done){}}),sender=createSender(stream,"run",200,25);
 expect(sender.emit({kind:"start",task:"x"})).toBe(true);expect(await sender.finish()).toBe(false);
});
