import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import {mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {boundFsmonitorV1,fsmonitorRunsV1} from "../../🌿️git/🟦️.ts";
import {systemFsmonitorPortsV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

setDefaultTimeout(120_000);
const scratch:string[]=[],darwin=process.platform==="darwin"?test:test.skip;
const git=(cwd:string,...args:string[])=>Bun.spawnSync(["git","-C",cwd,...args],{stdin:"ignore",stdout:"ignore",stderr:"ignore",env:{...process.env,GIT_CONFIG_GLOBAL:"/dev/null",GIT_CONFIG_NOSYSTEM:"1"}});
const repository=():string=>{const root=realpathSync(mkdtempSync(join(tmpdir(),"fsmonitor-")));scratch.push(root);git(root,"init","-q");return root;};
afterAll(()=>{for(const root of scratch){git(root,"fsmonitor--daemon","stop");rmSync(root,{recursive:true,force:true});}});

test("the declared bound is a quarter gigabyte checked every five minutes",()=>{
 expect(schema.definitions.Fsmonitor.const).toEqual({maximumBytes:268_435_456,checkMilliseconds:300_000});
});

test("the system ports attribute macOS daemons by socket, a Windows daemon only when it is the single one and running for the worktree, and none on Linux",async()=>{
 const root=repository(),calls:string[]=[];
 const run=async(command:string,args:readonly string[]):Promise<string>=>{
  calls.push(command);
  if(command==="ps")return ` 11 /usr/bin/git fsmonitor--daemon run --detach\n 12 git fsmonitor--daemon run\n 13 git status\n`;
  if(command==="lsof")return args.includes("11")?`p11\nf3\nn${root}/.git/fsmonitor--daemon.ipc\n`:"p12\nf3\nn->0x1\n";
  if(command==="powershell.exe")return JSON.stringify([{pid:21,ppid:1,started:"",command:"\"C:\\Git\\git.exe\" fsmonitor--daemon run git.exe"}]);
  throw Error(`unexpected ${command}`);
 };
 expect(await systemFsmonitorPortsV1("darwin",run,async()=>1).daemons(root)).toEqual([{pid:11,worktree:root},{pid:12,worktree:undefined}]);
 expect(await systemFsmonitorPortsV1("win32",run,async()=>1).daemons(root)).toEqual([{pid:21,worktree:undefined}]);
 expect(await systemFsmonitorPortsV1("linux",run,async()=>1).daemons(root)).toEqual([]);
 expect(calls).toEqual(["ps","lsof","lsof","powershell.exe"]);
 expect(await systemFsmonitorPortsV1("darwin",run,async()=>3).bytes(11)).toBe(3*1_048_576);
 expect(await systemFsmonitorPortsV1("darwin",run,async()=>null).bytes(11)).toBeNull();
});

darwin("a real fsmonitor daemon of a worktree is measured and stopped above the bound, kept below it, and a fresh one can start again",async()=>{
 const root=repository();
 expect(git(root,"-c","core.fsmonitor=true","fsmonitor--daemon","start").exitCode).toBe(0);
 expect(await fsmonitorRunsV1(root)).toBe(true);
 const kept=await boundFsmonitorV1(root,Number.MAX_SAFE_INTEGER,systemFsmonitorPortsV1());
 expect(kept?.stopped).toBe(false);
 expect(kept!.bytes).toBeGreaterThan(0);
 expect(await fsmonitorRunsV1(root)).toBe(true);
 const stopped=await boundFsmonitorV1(root,0,systemFsmonitorPortsV1());
 expect([stopped?.pid,stopped?.stopped]).toEqual([kept!.pid,true]);
 expect(await fsmonitorRunsV1(root)).toBe(false);
 expect(git(root,"-c","core.fsmonitor=true","fsmonitor--daemon","start").exitCode).toBe(0);
 expect(await fsmonitorRunsV1(root)).toBe(true);
});
