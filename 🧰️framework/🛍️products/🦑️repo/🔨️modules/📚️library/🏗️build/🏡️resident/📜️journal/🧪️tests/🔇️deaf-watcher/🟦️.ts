import {afterAll,expect,test} from "bun:test";
import {execFileSync} from "node:child_process";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {CHANGE_JOURNAL_POLICY_V1} from "../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📜️changes/🟦️.ts";
import {createChangeJournalClientV1} from "../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📜️changes/🧭️client/🟦️.ts";
import {POLICY_V1} from "../../../📨️protocol/🎚️policy/🟨️.mjs";
import {createWatchHubV1} from "../../../🔭️watch/🌐️hub/🟨️.mjs";
import {createWatchSupervisorV1} from "../../../🔭️watch/🟨️.mjs";
import {nativeWatcherUsableV1,residentWatcherV1} from "../../../🧪️tests/🟦️.ts";
import {requestChangeJournalV1,runChangeJournalHostV1,type ChangeWatchFactoryV1} from "../../🟦️.ts";

const binary=await residentWatcherV1(),native=await nativeWatcherUsableV1(binary),box=realpathSync(mkdtempSync(join(tmpdir(),"journal-deaf-")));
afterAll(()=>rmSync(box,{recursive:true,force:true}));
const watchers=():number[]=>execFileSync("ps",["-Ao","pid=,ppid=,comm="],{encoding:"utf8"}).split("\n").map(line=>line.trim().split(/\s+/u)).filter(row=>row[1]===String(process.pid)&&row[2]?.includes("repo-watch")).map(row=>Number(row[0]));

test.skipIf(!native||process.platform==="win32")("a frozen native watcher ends its service as deaf, is replaced, and the next client reads exact changes again",async()=>{
 const root=join(box,"w"),directory=join(box,"j"),hostDirectory=join(box,"h"),policy={...CHANGE_JOURNAL_POLICY_V1,deafProbeMilliseconds:1000,fenceTimeoutMilliseconds:3000,startTimeoutMilliseconds:20000};
 mkdirSync(root);
 let hub:ReturnType<typeof createWatchHubV1>|undefined;
 const createSupervisor:ChangeWatchFactoryV1=options=>{hub??=createWatchHubV1({binary:options.binary!});return createWatchSupervisorV1({...options,spawnProcess:hub.spawnProcess} as never) as never;};
 const host=await runChangeJournalHostV1({directory:hostDirectory,fence:".fence",exclude:{rooted:[".git"],names:[]},binary,watcherPolicy:POLICY_V1 as unknown as Record<string,unknown>,createSupervisor,renewWatcher:async()=>{await hub?.stop();},policy,residentBytes:()=>0});
 const until=async(done:()=>boolean):Promise<void>=>{while(!done())await Bun.sleep(20);};
 const client=createChangeJournalClientV1({directory,root,policy,environment:{SEMIO_REPO_CHANGES:"on"},start:async()=>{requestChangeJournalV1(hostDirectory,{root,directory});await until(()=>host.services.size>0);}});
 try{
  expect(await client.cursor()).toHaveProperty("epoch");
  const [frozen]=watchers();
  process.kill(frozen!,"SIGSTOP");
  await until(()=>host.services.size===0);
  const cursor=await client.cursor();
  if("exact" in cursor)throw Error(cursor.reason);
  expect(watchers()).not.toContain(frozen);
  writeFileSync(join(root,"a.txt"),"a");
  const answer=await client.since(cursor,[""]);
  expect(answer.exact&&answer.rows.map(row=>row[2])).toContain("a.txt");
 }finally{
  for(const pid of watchers())process.kill(pid,"SIGCONT");
  await host.stop("done");await hub?.stop();
 }
},90000);
