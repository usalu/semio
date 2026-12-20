import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import ts from "typescript";
import fixture from "./digest-progress.json" with {type:"json"};

const source=ts.createSourceFile("publication.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
const node=source.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="executableDigest");
if(!node)throw Error("executableDigest missing");
const code=ts.transpileModule(node.getText(source),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;

test("digest progress is bounded while reads and continuation remain complete",async()=>{
 let reads=0,now=0,yields=0,closed=0;const progress:number[]=[],expected=createHash("sha256"),block=Buffer.alloc(fixture.chunkBytes,42),count=fixture.blockMilliseconds.length*fixture.chunksPerBlock;
 const file={async read(buffer:Buffer){if(reads===count)return{bytesRead:0};now=fixture.blockMilliseconds[Math.floor(reads/fixture.chunksPerBlock)]!;block.copy(buffer);expected.update(block);reads++;return{bytesRead:block.length};},async close(){closed++;}};
 const control={async publish(value:{elapsedMs:number}){progress.push(value.elapsedMs);},async yieldContinuation(){yields++;}};
 const run=new Function("checkResourceLeaseControl","open","createHash","Date",code+";return executableDigest;")(()=>{},async()=>file,createHash,{now:()=>now});
 expect(await run("/artifact",new AbortController().signal,control)).toBe(expected.digest("hex"));
 expect(progress).toEqual(fixture.progressMilliseconds);expect(yields).toBe(fixture.blockMilliseconds.length);expect(reads).toBe(count);expect(closed).toBe(1);
});

test("digest cancellation remains checked after every continuation",async()=>{
 let reads=0,yields=0,closed=0;const stop=new AbortController(),reason=Error("cancelled");
 const file={async read(buffer:Buffer){buffer.fill(1);reads++;return{bytesRead:buffer.length};},async close(){closed++;}};
 const control={async publish(){},async yieldContinuation(){if(++yields===2)stop.abort(reason);}};
 const run=new Function("checkResourceLeaseControl","open","createHash",code+";return executableDigest;")(()=>stop.signal.throwIfAborted(),async()=>file,createHash);
 await expect(run("/artifact",stop.signal,control)).rejects.toBe(reason);expect(reads).toBe(fixture.chunksPerBlock*2);expect(closed).toBe(1);
});
