import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readStoreFilesV1} from "../🟦️.ts";

const root=mkdtempSync(join(tmpdir(),"store-read-")),silent=join(root,"never-answers");
afterAll(()=>rmSync(root,{recursive:true,force:true}));
const posix=process.platform==="win32"?test.skip:test;

test("a store that answers is read like the file system reads it, a missing file is null",()=>{
 const held=join(root,"held.json");writeFileSync(held,"{\"a\":1}");
 expect(readStoreFilesV1(join(root,"one"),[held,join(root,"gone.json")])).toEqual([readFileSync(held,"utf8"),null]);
});

posix("a store that never answers holds neither the read nor the end of the process, and counts as closed for a minute",()=>{
 expect(spawnSync("mkfifo",[silent]).status).toBe(0);
 const script=join(root,"compile.ts");
 writeFileSync(script,`import {readStoreFilesV1} from ${JSON.stringify(join(import.meta.dir,"..","🟦️.ts"))};
const limits={deadlineMilliseconds:300,closedMilliseconds:60000},root=${JSON.stringify(join(root,"two"))},path=${JSON.stringify(silent)};
const first=Date.now(),one=readStoreFilesV1(root,[path],limits),between=Date.now(),two=readStoreFilesV1(root,[path],limits);
console.log(JSON.stringify({one:one??null,two:two??null,waited:between-first,again:Date.now()-between}));`);
 const started=Date.now(),run=spawnSync(process.execPath,[script],{encoding:"utf8",timeout:20000});
 expect(run.status,run.stderr).toBe(0);
 const seen=JSON.parse(run.stdout) as {one:unknown;two:unknown;waited:number;again:number};
 expect([seen.one,seen.two]).toEqual([null,null]);
 expect(seen.waited).toBeGreaterThanOrEqual(300);
 expect(seen.again,"a closed store is not asked again").toBeLessThan(100);
 expect(Date.now()-started).toBeLessThan(10000);
 spawnSync("sh",["-c",`: <> "$0"`,silent]);
});
