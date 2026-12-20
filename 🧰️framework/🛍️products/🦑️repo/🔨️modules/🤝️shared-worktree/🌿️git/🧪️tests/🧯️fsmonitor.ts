import {expect,test} from "bun:test";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {boundFsmonitorV1,fsmonitorPidsV1,fsmonitorWorktreeFromDirsV1,fsmonitorWorktreeV1} from "../🟦️.ts";
import fixture from "./🧫️fixtures/🧯️fsmonitor.json" with {type:"json"};

const python=testPythonV1(),oracle=python===null?null:Bun.spawnSync([python,join(import.meta.dirname,"🐍️fsmonitor.py"),join(import.meta.dirname,"🧫️fixtures","🧯️fsmonitor.json")]).stdout.toString().trim().split("\n");

test("fsmonitor daemons are found in process listings and attributed by their IPC socket, alike with the Python oracle",()=>{
 for(const vector of fixture.listings){expect([vector.id,fsmonitorPidsV1(vector.text)]).toEqual([vector.id,vector.pids]);if(oracle!==null)expect(oracle).toContain(`pids:${vector.id}:${JSON.stringify(vector.pids).replaceAll(",",", ")}`);}
 for(const vector of fixture.sockets){expect([vector.id,fsmonitorWorktreeV1(vector.text)??null]).toEqual([vector.id,vector.worktree]);if(oracle!==null)expect(oracle).toContain(`socket:${vector.id}:${JSON.stringify(vector.worktree)}`);}
});

test("a daemon whose socket is named relative to its directory is attributed to the first numbered directory it holds, alike with the Python oracle",()=>{
 for(const vector of fixture.dirs){expect([vector.id,fsmonitorWorktreeFromDirsV1(vector.text)??null]).toEqual([vector.id,vector.worktree]);if(oracle!==null)expect(oracle).toContain(`dirs:${vector.id}:${JSON.stringify(vector.worktree)}`);}
});

test("the bound stops only the measured daemon of the own worktree above the declared bytes, alike with the Python oracle",async()=>{
 for(const vector of fixture.bounds){
  const stopped:string[]=[];
  const found=await boundFsmonitorV1(vector.worktree,vector.maximum,{daemons:async()=>vector.daemons.map(daemon=>({pid:daemon.pid,worktree:daemon.worktree??undefined})),bytes:async pid=>(vector.bytes as Readonly<Record<string,number|undefined>>)[String(pid)]??null,stop:async worktree=>{stopped.push(worktree);return true;}});
  expect([vector.id,found??null]).toEqual([vector.id,vector.expected]);
  expect([vector.id,stopped]).toEqual([vector.id,vector.expected?.stopped===true?[vector.worktree]:[]]);
  if(oracle!==null){const line=oracle.find(item=>item.startsWith(`bound:${vector.id}:`))!;expect(JSON.parse(line.slice(`bound:${vector.id}:`.length))).toEqual(vector.expected);}
 }
 expect(await boundFsmonitorV1("/w",1,{daemons:async()=>{throw Error("listing failed");},bytes:async()=>1,stop:async()=>true})).toBeUndefined();
});
