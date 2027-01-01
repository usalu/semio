import {expect,test} from "bun:test";
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./journal.json" with {type:"json"};
import {snapshotProgressRowsV1,snapshotReplayProgressV1} from "../📒️journal.ts";

async function collectJournal(path:string,signal?:AbortSignal):Promise<Readonly<{entries:Record<string,[string,string|null]>;written:ReadonlyMap<string,string>}>|undefined>{
 const entries:Record<string,[string,string|null]>=Object.create(null),written=new Map<string,string>();
 const read=await snapshotReplayProgressV1(path,([file,print,hash,left])=>{
  entries[file]=[print,hash];
  written.set(file,left);
 },signal);
 return read?{entries,written}:undefined;
}

const scratch=async(run:(path:string)=>Promise<void>)=>{const dir=mkdtempSync(join(tmpdir(),"semio-journal-"));try{await run(join(dir,"journal.jsonl"));}finally{rmSync(dir,{recursive:true,force:true});}};
const oracle=(path:string)=>{
 const entries:Record<string,[string,string|null]>=Object.create(null),written=new Map<string,string>();
 for(const line of readFileSync(path,"utf8").split("\n")){
  try{
   const row = JSON.parse(line);
   if (!Array.isArray(row) || row.length !== 4) continue;
   const [file,print,hash,left] = row;
   if ([file,print,left].some(value => typeof value !== "string") || (hash !== null && typeof hash !== "string")) continue;
   if (file.includes("\0") || /(?:^|\/)(?:\.|\.\.)?(?:\/|$)/u.test(file)) continue;
   entries[file]=[print,hash];written.set(file,left);
  }catch{}
 }
 return {entries,written};
};
const rows=(result:NonNullable<Awaited<ReturnType<typeof collectJournal>>>)=>Object.entries(result.entries).map(([file,entry])=>[file,entry,result.written.get(file)]);

test("journal replays fixture records in order and tolerates damage",()=>scratch(async path=>{
 writeFileSync(path,fixture.lines.join("\n"));
 const result=(await collectJournal(path))!;
 expect(rows(result)).toEqual(fixture.expected);
 expect(result).toEqual(oracle(path));
}));

test("journal preserves UTF-8 decoding across chunks and final records",()=>scratch(async path=>{
 const prefix=Buffer.from(" ".repeat(65533));
 const bytes=Buffer.concat([prefix,Buffer.from(JSON.stringify(["🧬","first",null,"1"])+"\r\n"),Buffer.from([0x5b,0x22,0xff,0x22,0x2c,0x22,0x70,0x22,0x2c,0x6e,0x75,0x6c,0x6c,0x2c,0x22,0x32,0x22,0x5d,0x0a]),Buffer.from(JSON.stringify(["🧬","last","h","3"]))]);
 writeFileSync(path,bytes);
 expect(await collectJournal(path)).toEqual(oracle(path));
}));

test("missing journal returns undefined and cancellation propagates",()=>scratch(async path=>{
 expect(await collectJournal(path)).toBeUndefined();
 writeFileSync(path,Buffer.alloc(8*1024*1024,0x20));
 const abort=new AbortController();
 const reading=collectJournal(path,abort.signal);
 setTimeout(()=>abort.abort(),0);
 await expect(reading).rejects.toMatchObject({name:"AbortError"});
}));

test("journal yields valid rows in wire order and stops on consumer cancellation",()=>scratch(async path=>{
 writeFileSync(path,fixture.lines.join("\n"));
 const received=[];
 for await(const [file,,,written] of snapshotProgressRowsV1(path))received.push([file,written]);
 expect(received).toEqual(fixture.streamed);
 const abort=new AbortController();
 const reading=snapshotProgressRowsV1(path,abort.signal);
 expect((await reading.next()).value).toEqual(JSON.parse(fixture.lines[0]!));
 const reason=Error("stop reading after the first row");
 abort.abort(reason);
 await expect(reading.next()).rejects.toBe(reason);
}));

test("replay reports an unreadable journal and preserves an entry-store failure",()=>scratch(async path=>{
 expect(await snapshotReplayProgressV1(path,()=>{throw Error("unexpected row");})).toBe(false);
 writeFileSync(path,JSON.stringify(["foo","fingerprint",null,"17"])+"\n");
 const fault=Error("entry store write failed");
 await expect(snapshotReplayProgressV1(path,()=>{throw fault;})).rejects.toBe(fault);
 const seen: unknown[]=[];
 expect(await snapshotReplayProgressV1(path,row=>seen.push(row))).toBe(true);
 expect(seen).toEqual([["foo","fingerprint",null,"17"]]);
}));
