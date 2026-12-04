import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {join} from "node:path";
import {concurrentEditV1,retryOnConcurrentEditV1} from "../🟦️.ts";
import cases from "./diagnostic.json" with {type:"json"};
import schema from "./diagnostic.schema.json" with {type:"json"};

test("inner and outer retry keep typed evidence without attributing an anchor edit",async()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);const db=new Database(":memory:");
 try{const outer=await import(join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧷️format-stamps/🟨️.mjs"));for(const row of cases){const original=concurrentEditV1(row.reason as "input"|"bytes",row.path,row.detail,row.operation as "build"|"snapshot");let message="",calls=0;
 await retryOnConcurrentEditV1("build",async()=>{if(++calls===1)throw original;return true;},{onRetry:event=>{message=event.text;},sleep:async()=>{},environment:{LANG:"fr"}});
 const oracle=db.query("select ?1 as anchor,?2 as detail,?3 as operation").get(row.path,row.detail,row.operation) as {anchor:string;detail:string;operation:string};
 for(const value of Object.values(oracle))expect(message).toContain(value);expect(message).not.toContain("Another process edited");expect(message).toContain("Bezugspunkt");
 const stale=outer.staleImplementationOfV1(original),rendered=outer.renderEditRestartV1(["en","de"],stale.edit,{delay:1,attempt:1,maximum:2},stale.diagnostic);for(const value of Object.values(oracle))expect(rendered).toContain(value);expect(rendered).not.toContain("kept editing");
 }}finally{db.close();}
});


test("wrapped and exhausted details stay bounded and single-line",async()=>{
 const original=concurrentEditV1("input","/anchor","long\n"+"x".repeat(400),"build"),events:string[]=[];let calls=0;
 const failure=await retryOnConcurrentEditV1("build",async()=>{calls++;throw original;},{onRetry:event=>events.push(event.text),sleep:async()=>{},environment:{LANG:"en"}}).catch(error=>error);
 expect(calls).toBe(4);expect(events[0]).toContain("Operation build; detail: long "+"x".repeat(235));expect(events[0]).not.toContain("x".repeat(236));expect(failure.message).toContain("Operation build; detail: long ");
 const outer=await import(join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧷️format-stamps/🟨️.mjs")),stale=outer.staleImplementationOfV1(new Error("wrapper",{cause:failure}));expect(stale.diagnostic.detail.length).toBe(240);expect(stale.diagnostic.detail).not.toContain("\n");expect(stale.diagnostic.operation).toBe("build");
});
