import Ajv from "ajv";
import {Database} from "bun:sqlite";
import overlap from "./overlap.json" with {type:"json"};
import waitRecord from "../../⏳️unit-waits/🧬️schema/🔣️.json" with {type:"json"};
/** ⏳️ Contract: the waiting compile units of a broker are published atomically below the gate directory, read back only while their process lives and they are fresh, and shown by `repo capacity status` in the chosen language.
 * @see ../../⏳️unit-waits/🟦️.ts */
import vectors from "./records.json" with {type:"json"};
import {existsSync,mkdtempSync,rmSync,writeFileSync,mkdirSync,readdirSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {expect,test} from "bun:test";
import type {UnitWaitV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts";
import {createUnitWaitPublisherV1,readUnitWaitsV1,unitWaitLinesV1,writeUnitWaitsV1} from "../../⏳️unit-waits/🟦️.ts";

const row:UnitWaitV1={unit:"syn",reason:"queue",predictedMegabytes:612,seconds:40,place:1,count:1,running:2,heldMegabytes:500,budgetMegabytes:700,grantMegabytes:614,foreignMegabytes:0};
const brokerId="00000000-0000-4000-8000-000000000001";
const scratch=()=>mkdtempSync(join(tmpdir(),"unit-waits-"));

test("rows are written atomically, read while fresh and alive, and removed when empty",()=>{
 const directory=scratch();
 try{
  writeUnitWaitsV1(directory,brokerId,[row],1000);
  expect(readUnitWaitsV1(directory,2000).map(record=>({pid:record.pid,rows:record.rows}))).toEqual([{pid:process.pid,rows:[row]}]);
  expect(readUnitWaitsV1(directory,1000+3*10000+1),"stale after three publish periods").toEqual([]);
  expect(existsSync(join(directory,"unit-waits",`${process.pid}-${brokerId}.json`)),"the broker owns its file").toBe(true);
  writeUnitWaitsV1(directory,brokerId,[row],5000);
  writeUnitWaitsV1(directory,brokerId,[],5001);
  expect(readUnitWaitsV1(directory,5002)).toEqual([]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a record of a dead process and a torn file are dropped, never shown",()=>{
 const directory=scratch();
 try{
  mkdirSync(join(directory,"unit-waits"),{recursive:true});
  writeFileSync(join(directory,"unit-waits",`999999-${brokerId}.json`),JSON.stringify({v:1,pid:999999,brokerId,atMs:1000,rows:[row]}));
  writeFileSync(join(directory,"unit-waits","torn.json"),"{\"v\":1,");
  expect(readUnitWaitsV1(directory,1500,()=>false)).toEqual([]);
  expect(existsSync(join(directory,"unit-waits",`999999-${brokerId}.json`))).toBe(true);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the status lines name the unit, its place and how long it waits, in English and German",()=>{
 const directory=scratch();
 try{
  writeUnitWaitsV1(directory,brokerId,[row,{...row,unit:"quote",reason:"growth",place:0,count:0}],10000);
  const records=readUnitWaitsV1(directory,10000);
  const en=unitWaitLinesV1("en",records,12000),de=unitWaitLinesV1("de",records,12000);
  expect(en[0]).toBe(`[capacity]   unit wait, pid ${process.pid}: unit syn waits in the broker queue (place 1 of 1): it needs about 612 MB, the 2 running unit(s) hold 500 MB of the 700 MB budget; waited 42 s`);
  expect(en[1]).toContain("unit quote waits for a wider memory grant");
  expect(de[0]).toContain("Einheit syn wartet in der Warteschlange des Brokers (Platz 1 von 1)");
  expect(de[0]).toContain("42 s gewartet");
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the publisher writes into the gate directory of its environment and never throws",()=>{
 const directory=scratch();
 try{
  const publish=createUnitWaitPublisherV1({SEMIO_HOST_CAPACITY_DIRECTORY:directory});
  publish([row]);
  expect(readUnitWaitsV1(directory,Date.now())).toHaveLength(1);
  publish([]);
  expect(readUnitWaitsV1(directory,Date.now())).toEqual([]);
  expect(()=>createUnitWaitPublisherV1({SEMIO_HOST_CAPACITY_DIRECTORY:join(directory,"\0bad")})([row])).not.toThrow();
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("an observation skips malformed records and cannot remove a newer publication",()=>{
 const directory=scratch(), folder=join(directory,"unit-waits");
 try{
  mkdirSync(folder);
  const accepts=new Ajv().compile(waitRecord);
  expect(accepts({v:1,pid:3,brokerId,atMs:1000,rows:[row]})).toBe(true);
  for(const record of vectors.invalid){
   expect(accepts(record)).toBe(false);
   writeFileSync(join(folder,`3-${brokerId}.json`),JSON.stringify(record));
   expect(readUnitWaitsV1(directory,1500,()=>true)).toEqual([]);
  }
  writeUnitWaitsV1(directory,brokerId,[row],1000,3);
  const old=readUnitWaitsV1(directory,1500,()=>{
   writeUnitWaitsV1(directory,brokerId,[row],vectors.replacedAt,3);
   return false;
  });
  expect(old).toEqual([]);
  expect(readUnitWaitsV1(directory,2000,()=>true).map(record=>record.atMs)).toEqual([vectors.replacedAt]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("overlapping brokers keep independent live reports and retire only their own rows",()=>{
 const directory=scratch(),db=new Database(":memory:");
 try{
  const publishers=[createUnitWaitPublisherV1({SEMIO_HOST_CAPACITY_DIRECTORY:directory}),createUnitWaitPublisherV1({SEMIO_HOST_CAPACITY_DIRECTORY:directory})];
  const identities:string[]=[];
  for(const step of overlap){
   publishers[step.publisher]!((step.units.map(unit=>({...row,unit}))) as UnitWaitV1[]);
   const records=readUnitWaitsV1(directory,Date.now(),()=>true);
   const actual=db.query("select value from json_each(?1) order by value").all(JSON.stringify(records.flatMap(record=>record.rows.map(item=>item.unit)))) as {value:string}[];
   expect(actual.map(item=>item.value)).toEqual(step.expected);
   expect(new Set(records.map(record=>record.brokerId)).size).toBe(records.length);
   if(step.units.length){
    const id=records.find(record=>record.rows.some(item=>item.unit===step.units[0]))!.brokerId;
    if(identities[step.publisher])expect(id).toBe(identities[step.publisher]);
    else identities[step.publisher]=id;
   }
  }
  expect(existsSync(join(directory,"unit-waits"))&&readdirSync(join(directory,"unit-waits"))).toEqual([]);
 }finally{db.close();rmSync(directory,{recursive:true,force:true});}
});

test("the reader checks filename ownership and orders same-process brokers deterministically",()=>{
 const directory=scratch(),folder=join(directory,"unit-waits"),other="00000000-0000-4000-8000-000000000002";
 try{
  writeUnitWaitsV1(directory,other,[row],1000,3);
  writeUnitWaitsV1(directory,brokerId,[row],1000,3);
  writeFileSync(join(folder,`4-${brokerId}.json`),JSON.stringify({v:1,pid:3,brokerId,atMs:1000,rows:[row]}));
  writeFileSync(join(folder,`3-${other.replace(/2$/,"3")}.json`),JSON.stringify({v:1,pid:3,brokerId:other,atMs:1000,rows:[row]}));
  expect(readUnitWaitsV1(directory,1000,()=>true).map(record=>record.brokerId)).toEqual([brokerId,other]);
  expect(readdirSync(folder)).toHaveLength(4);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
