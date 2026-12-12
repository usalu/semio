import {test,expect} from "bun:test";
import {createNativeStorageJournalProjectionV1,encodeNativeStorageJournalLineV1,parseNativeStorageJournalLineV1} from "../../📜️journal/🟦️.ts";
import corpus from "./🔣️.json";

const at=(root:string)=>JSON.parse(JSON.stringify(corpus.events).replaceAll("{root}",root.replaceAll("\\","\\\\")));

/** 🚚️ Law: a journal written at root A is byte-identical to the one written at root B, never names either root, and projects at B to exactly the state that A's absolute events describe, relocated. */
test("a journal written at one image root reads identically at another",()=>{
 const text=(root:string)=>at(root).map((event:unknown)=>encodeNativeStorageJournalLineV1(event,root)).join("");
 const written=text(corpus.rootA);
 expect(text(corpus.rootB)).toBe(written);
 expect(written).not.toContain(corpus.rootA);
 expect(written).not.toContain(corpus.rootB);
 const project=(root:string)=>createNativeStorageJournalProjectionV1().project({version:1,text:written,root,capacityBytes:corpus.capacityBytes},()=>{});
 const a=project(corpus.rootA),b=project(corpus.rootB);
 expect(JSON.stringify(b)).toBe(JSON.stringify(a).replaceAll(corpus.rootA,corpus.rootB));
 expect(a.allocations[0]!.child!.directory.startsWith(corpus.rootA+"/")).toBe(true);
 for(const line of written.slice(0,-1).split("\n"))expect(encodeNativeStorageJournalLineV1(parseNativeStorageJournalLineV1(line,corpus.rootB),corpus.rootB)).toBe(line+"\n");
});

/** 🚚️ Only relative directories are admitted: an absolute or escaping field is refused instead of being rebased. */
test("a journal directory outside the relative form is refused",()=>{
 for(const directory of corpus.refused)expect(()=>parseNativeStorageJournalLineV1(JSON.stringify({type:"x",allocation:{child:{directory}}}),corpus.rootB)).toThrow("Relative Native journal directory required");
});
