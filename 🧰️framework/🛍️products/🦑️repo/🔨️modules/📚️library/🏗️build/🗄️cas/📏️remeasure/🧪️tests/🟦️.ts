import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readCasUsageHintV1} from "../../🧹️collector/🟦️.ts";
import {remeasureStaleCasUsageV1} from "../🟦️.ts";

const GiB=2**30,directories:string[]=[];
afterAll(()=>{for(const directory of directories)rmSync(directory,{recursive:true,force:true});});
const store=(hint?:{bytes:number;atMs:number})=>{const root=mkdtempSync(join(tmpdir(),"cas-remeasure-"));directories.push(root);mkdirSync(join(root,"v1"),{recursive:true});if(hint)writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,...hint,contentBytes:hint.bytes}));return root;};
const policy={usageMaximumMilliseconds:900_000},now=10_000_000;

test("a figure older than the maximum is measured again and recorded for every reader; the census figure it replaces is the stale one of the incident",async()=>{
 const root=store({bytes:Math.round(48.32*GiB),atMs:now-9_000_000});let walks=0;
 expect(await remeasureStaleCasUsageV1(root,now,async()=>{walks++;return 116*GiB;},policy)).toBe(true);
 expect(walks).toBe(1);
 expect(await readCasUsageHintV1(root)).toEqual({bytes:116*GiB,atMs:now});
});

test("a fresh figure is left alone and the store is not walked",async()=>{
 const root=store({bytes:48*GiB,atMs:now-899_000});let walks=0;
 expect(await remeasureStaleCasUsageV1(root,now,async()=>{walks++;return 1;},policy)).toBe(false);
 expect(walks).toBe(0);
 expect((await readCasUsageHintV1(root))?.bytes).toBe(48*GiB);
});

test("a store that was never measured is measured, a failing walk records nothing and does not throw",async()=>{
 const root=store();
 expect(await remeasureStaleCasUsageV1(root,now,async()=>5*GiB,policy)).toBe(true);
 expect((await readCasUsageHintV1(root))?.bytes).toBe(5*GiB);
 const broken=store({bytes:GiB,atMs:now-9_000_000});
 expect(await remeasureStaleCasUsageV1(broken,now,async()=>{throw Error("walk failed");},policy)).toBe(false);
 expect((await readCasUsageHintV1(broken))?.bytes).toBe(GiB);
});
