import {expect,test} from "bun:test";
import {execFileSync} from "node:child_process";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {testFileTextV1} from "../../../📖️texts/🟦️.ts";
import policy from "../../../🔣️.json" with {type:"json"};
import vectors from "./🧫️vectors.json" with {type:"json"};
import {ensureTestFileNeedsV1,machineTestFileNeedsPortsV1,type ManagedToolProgressV1} from "../../🟦️.ts";
import type {TestFilePolicyV1} from "../../../🟦️.ts";

const here=dirname(fileURLToPath(import.meta.url)),signal=new AbortController().signal,posix=process.platform!=="win32";

/** 🧪️ The fake `repo` of one case: it logs its folder and arguments, answers `tools verify` with the exit of the case until a successful `tools setup` heals it. */
function fakeRepo(directory:string,heals:boolean,verify:number,setup:number):Readonly<{program:string;log:string;environment:Record<string,string>}>{
 const program=join(directory,"repo"),log=join(directory,"calls.log"),mark=join(directory,"healed");
 writeFileSync(program,'#!/bin/sh\necho "$PWD $*" >> "$FAKE_LOG"\ncase "$2" in\n verify) [ -f "$FAKE_MARK" ] && exit 0; exit "$FAKE_VERIFY";;\n setup) if [ "$FAKE_SETUP" = 0 ] && [ "$FAKE_HEALS" = 1 ]; then : > "$FAKE_MARK"; fi; exit "$FAKE_SETUP";;\nesac\n');
 chmodSync(program,0o755);
 return{program,log,environment:{FAKE_LOG:log,FAKE_MARK:mark,FAKE_VERIFY:String(verify),FAKE_SETUP:String(setup),FAKE_HEALS:heals?"1":"0",PATH:process.env.PATH??""}};
}

const oracle=JSON.parse(execFileSync("python3",["-I",join(here,"🐍️oracle.py"),join(here,"🧫️vectors.json")],{encoding:"utf8"})) as Record<string,{met:boolean;unmet:string[];setupCalls:number;unusable:string|null;verifyCalls:number}>;

test.skipIf(!posix)("every vector of the machine tool probe matches the independent Python oracle, and a broken repo tool is told apart from a missing tool",async()=>{
 for(const row of vectors.cases){
  const directory=mkdtempSync(join(tmpdir(),"semio-tool-root-"));
  try{
   const fake=fakeRepo(directory,row.heals,row.verify,row.setup),ports=machineTestFileNeedsPortsV1({root:directory,repo:fake.program,environment:fake.environment,platform:"linux"}),events:ManagedToolProgressV1[]=[];
   const outcome=await ensureTestFileNeedsV1({file:"x",managed:vectors.tools},ports,signal,policy as TestFilePolicyV1,{report:event=>events.push(event)});
   const calls=existsSync(fake.log)?readFileSync(fake.log,"utf8").trim().split("\n"):[],expected=oracle[row.name]!;
   expect(outcome.met,row.name).toBe(expected.met);
   expect(outcome.met?[]:outcome.unmet.map(unmet=>unmet.id),row.name).toEqual(expected.unmet);
   expect(calls.filter(call=>call.includes(" tools setup ")).length,row.name).toBe(expected.setupCalls);
   expect(calls.filter(call=>call.includes(" tools verify ")).length,row.name).toBe(expected.verifyCalls);
   expect(ports.unusable?.()??null,row.name).toBe(expected.unusable);
   expect(events.some(event=>event.state==="unusable"),row.name).toBe(expected.unusable!==null);
  }finally{rmSync(directory,{recursive:true,force:true});}
 }
});

test.skipIf(!posix)("the repo tool runs in the tool root of the machine, never in the overlay it checks the conditions of",async()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"semio-tool-root-"))),overlay=join(directory,"overlay"),live=join(directory,"live");
 try{
  mkdirSync(overlay);mkdirSync(live);
  const fake=fakeRepo(directory,true,1,0),ports=machineTestFileNeedsPortsV1({root:overlay,toolRoot:live,repo:fake.program,environment:fake.environment,platform:"linux"});
  expect(await ensureTestFileNeedsV1({file:"x",managed:["rust"]},ports,signal,policy as TestFilePolicyV1)).toEqual({met:true,provisioned:["rust"]});
  const folders=readFileSync(fake.log,"utf8").trim().split("\n").map(call=>call.split(" ")[0]);
  expect(folders.length).toBe(3);
  for(const folder of folders)expect(realpathSync(folder)).toBe(live);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a machine without a repo binary fails at once with the bilingual unusable notice and never provisions",async()=>{
 const ports=machineTestFileNeedsPortsV1({root:here,repo:undefined,environment:{},platform:"linux"}),events:ManagedToolProgressV1[]=[],begin=Date.now();
 const outcome=await ensureTestFileNeedsV1({file:"x",managed:["rust"]},ports,signal,policy as TestFilePolicyV1,{report:event=>events.push(event)});
 expect(outcome).toEqual({met:false,unmet:[{kind:"managed",id:"rust"}],provisioned:[]});
 expect(events).toEqual([{phase:"verify",state:"started",tools:["rust"]},{phase:"verify",state:"unusable",tools:["rust"],detail:"no repo binary"}]);
 expect(Date.now()-begin).toBeLessThan(2000);
 expect(testFileTextV1("en","run.needs-unusable",{file:"x",tools:"rust",detail:"exit 75"})).toBe("[test-file] x: the repo tool of this machine cannot run (exit 75), so managed tools rust cannot be checked or prepared here; not verified");
 expect(testFileTextV1("de","run.needs-unusable",{file:"x",tools:"rust",detail:"exit 75"})).toContain("lässt sich nicht ausführen (exit 75)");
});
