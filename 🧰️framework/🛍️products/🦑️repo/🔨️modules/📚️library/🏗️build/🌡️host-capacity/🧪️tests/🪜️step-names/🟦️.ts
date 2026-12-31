import {expect,test} from "bun:test";
import {spawn} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import vectors from "./vectors.json" with {type:"json"};

const scheduled=join(import.meta.dir,"📜️driver.ts");

/** 🪜️ The two bookings of one `capacity run` each name their step, so a reader never takes them for two bookings held beside each other. */
for(const row of vectors.cases)test(`each admission line of a capacity run names its step (${row.language})`,async()=>{
 const directory=mkdtempSync(join(tmpdir(),"sn-"));
 try{
  const child=spawn(process.execPath,[scheduled,directory],{stdio:["ignore","pipe","pipe"],env:{...process.env,SEMIO_LANGUAGE:row.language,SEMIO_SCHEDULED_JOB:undefined}});
  let diagnostics="";child.stderr.on("data",chunk=>{diagnostics+=chunk;});
  expect(await new Promise<number|null>(resolve=>child.once("close",resolve))).toBe(0);
  const admitted=diagnostics.split("\n").filter(line=>/^\[capacity\] (admitted|zugelassen)/u.test(line)||line.includes(" MB "));
  expect(admitted).toHaveLength(row.lines.length);
  row.lines.forEach((line,index)=>{expect(admitted[index]).toContain(line.step);expect(admitted[index]).toContain(`${line.asks} MB`);});
 }finally{rmSync(directory,{recursive:true,force:true});}
},60000);
