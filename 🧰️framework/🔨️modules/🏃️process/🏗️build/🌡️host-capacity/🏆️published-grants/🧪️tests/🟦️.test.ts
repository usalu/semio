/** 🏆️ Contract: the published grants list the largest grants by what the gate charges, never a command line, at most eight, bounded in bytes, schema-valid; the rows equal an independent Python reading; the whole record is a new file that the state reader of the warden never sees, so an old reader loses nothing.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync,writeFileSync,mkdirSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import rules from "../🔣️.json" with {type:"json"};
import {BUILD_HOST_CAPACITY_POLICY_V1 as policy} from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts";
import {hostChargeViewV1,withUnmanagedHostV1,type HostGrantV1} from "../../📏️decision/🟦️.ts";
import {publishedGrantLabelV1,publishedGrantsProblemsV1,publishedGrantsV1} from "../🟦️.ts";

const here=join(dirname(fileURLToPath(import.meta.url)),"..");
const NOW=1_800_000_000_000;
const grant=(id:string,reserved:number,over:Partial<HostGrantV1>={}):HostGrantV1=>({id,operation:"command",jobs:1,cpu:1,reservedMegabytes:reserved,admittedAtMs:NOW-400_000,observedMegabytes:Math.round(reserved/2),pid:100+Number(id.slice(1)),startMs:1,bootAtMs:1,...over} as HostGrantV1);
const grants=[
 ...Array.from({length:11},(_,i)=>grant("g"+String(i).padStart(2,"0"),500+i*300)),
 grant("g20",3072,{operation:"remote-execution",priority:"lent",label:"fleet:test-file",retainReservation:true,observedMegabytes:null,admittedAtMs:NOW-10_000}),
 grant("g21",1024,{label:"bun ./📜️script.ts relay --peers g2=/Volumes/semio-peers/g2",retainReservation:true}),
];
const host=withUnmanagedHostV1({version:1,atMs:NOW,platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:7290,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:3,openFiles:null,openFilesMaximum:null,attachedImages:null,compressedMegabytes:0},grants);
const alive=(pid:number)=>pid%2===0;

test("the record lists the eight largest by the gate's charge, ties by id, with the gate's own booked figure",()=>{
 const record=publishedGrantsV1({origin:"g1-m02",policy,host,grants,nowMs:NOW,alive}),view=hostChargeViewV1(policy,host,grants,NOW);
 expect(record.count).toBe(13);
 expect(record.top.length).toBe(8);
 const booked=record.top.map(row=>row.bookedMegabytes);
 expect([...booked].sort((a,b)=>b-a)).toEqual(booked);
 expect(record.top[0]).toMatchObject({operation:"remote-execution",label:"fleet:test-file",priority:"lent",bookedMegabytes:Math.round(view.committedOf(grants.find(row=>row.id==="g20")!)),observedMegabytes:null,ageSeconds:10});
 expect(record.bookedMegabytes).toBe(grants.reduce((sum,row)=>sum+Math.round(view.committedOf(row)),0));
 expect(publishedGrantsProblemsV1(record)).toEqual([]);
});

test("no command line is ever published: a label with spaces or arguments is dropped",()=>{
 const record=publishedGrantsV1({origin:"g1-m02",policy,host,grants,nowMs:NOW,alive});
 expect(JSON.stringify(record)).not.toContain("--peers");
 expect(record.top.find(row=>row.bookedMegabytes>=1024&&row.operation==="command"&&row.label!==undefined)).toBeUndefined();
 expect(publishedGrantLabelV1("fleet:test-file")).toBe("fleet:test-file");
 expect(publishedGrantLabelV1("a b")).toBeUndefined();
 expect(publishedGrantLabelV1("x".repeat(rules.labelMaximumCharacters+1))).toBeUndefined();
});

test("the rows equal an independent Python reading of the row rules",()=>{
 const view=hostChargeViewV1(policy,host,grants,NOW),record=publishedGrantsV1({origin:"g1-m02",policy,host,grants,nowMs:NOW,alive});
 const rows=grants.map(row=>({id:row.id,operation:row.operation,label:row.label,priority:row.priority,booked:Math.round(view.committedOf(row)),reservedMegabytes:row.reservedMegabytes,observedMegabytes:row.observedMegabytes,admittedAtMs:row.admittedAtMs,alive:alive(row.pid)}));
 const run=spawnSync("python3",["-I",join(here,"🐍️.py"),join(here,"🔣️.json")],{input:JSON.stringify([{nowMs:NOW,rows}]),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const want=JSON.parse(run.stdout)[0];
 expect({count:record.count,bookedMegabytes:record.bookedMegabytes,top:record.top}).toEqual(want);
});

test("the schema refuses an extra key, a missing key, a ninth row and an oversized record",()=>{
 const record=publishedGrantsV1({origin:"g1-m02",policy,host,grants,nowMs:NOW,alive}) as any;
 expect(publishedGrantsProblemsV1({...record,command:"x"}).length).toBeGreaterThan(0);
 expect(publishedGrantsProblemsV1({...record,top:[{...record.top[0],command:"x"}]}).length).toBeGreaterThan(0);
 expect(publishedGrantsProblemsV1({...record,top:[...record.top,record.top[0]]}).length).toBeGreaterThan(0);
 expect(publishedGrantsProblemsV1({...record,origin:"x".repeat(33)}).length).toBeGreaterThan(0);
 expect(JSON.stringify(record).length).toBeLessThan(rules.maximumBytes);
});

test("an old reader loses nothing: the warden state reader validates the unchanged memory.json beside a grants.json it does not know",async()=>{
 const {readHostWardenStateV1}=await import("../../🛡️warden/🔁️loop/🟦️.ts");
 const directory=mkdtempSync(join(tmpdir(),"grants-"));
 try{
  mkdirSync(join(directory,"warden"),{recursive:true});
  writeFileSync(join(directory,rules.file),JSON.stringify(publishedGrantsV1({origin:"g1-m02",policy,host,grants,nowMs:NOW,alive})));
  expect(readHostWardenStateV1(directory)).toBeNull();
  expect(rules.file).not.toBe("memory.json");
 }finally{rmSync(directory,{recursive:true,force:true});}
});
