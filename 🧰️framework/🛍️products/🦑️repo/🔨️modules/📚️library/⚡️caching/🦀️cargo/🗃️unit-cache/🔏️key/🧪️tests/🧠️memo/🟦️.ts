import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync,chmodSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readProbeMemoV1,rustSysrootV1,toolchainIdentityV1,writeProbeMemoV1} from "../../🟦️.ts";

/** 🧠️ Contract: a compiler probe (`-vV`, `--print sysroot`) is spawned once per Cargo process, not once a minute: a build that compiles a unit every ~85 s used to launch the compiler twice per unit, and on a host that holds every process launch for seconds that was most of the unit's time.
 * @see ../../🟦️.ts (`readProbeMemoV1`, `toolchainIdentityV1`, `rustSysrootV1`) */
const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"semio-probe-memo-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const posix=process.platform!=="win32";

test("a memo answers only for the Cargo process that took it and only within its hour",()=>{
 const memo=join(fresh(),"tc-x");
 expect(readProbeMemoV1(memo,100)).toBeUndefined();
 writeProbeMemoV1(memo,"rustc 1.0\ncommit-hash: abc\n",100);
 expect(readProbeMemoV1(memo,100)).toBe("rustc 1.0\ncommit-hash: abc\n");
 expect(readProbeMemoV1(memo,101)).toBeUndefined();
 expect(readProbeMemoV1(memo,100,Date.now()+3_599_000)).toBe("rustc 1.0\ncommit-hash: abc\n");
 expect(readProbeMemoV1(memo,100,Date.now()+3_601_000)).toBeUndefined();
 writeProbeMemoV1(memo,"",100);
 expect(readProbeMemoV1(memo,100)).toBe("");
 writeFileSync(memo,"no owner line");
 expect(readProbeMemoV1(memo,100)).toBeUndefined();
});

test.skipIf(!posix)("the compiler is launched once however many units ask, and again for another Cargo process or an expired memo",()=>{
 const root=fresh(),count=join(root,"count"),compiler=join(root,"fake-rustc");
 writeFileSync(compiler,`#!/bin/sh\necho x >> '${count}'\nif [ "$1" = "-vV" ]; then printf 'rustc 9.9.9\\ncommit-hash: 0123456789012345678901234567890123456789\\n'; else printf '/sysroot/9.9.9\\n'; fi\n`);chmodSync(compiler,0o755);
 const inner=[compiler],environment={},runs=()=>existsSync(count)?readFileSync(count,"utf8").trim().split("\n").length:0;
 for(let unit=0;unit<20;unit++){
  expect(toolchainIdentityV1(root,inner,environment)).toContain("rustc 9.9.9");
  expect(rustSysrootV1(root,inner,environment)).toBe("/sysroot/9.9.9");
 }
 expect(runs()).toBe(2);
 const memos=["tc-","sr-"].flatMap(prefix=>[...new Bun.Glob(prefix+"*").scanSync(root)]).map(name=>join(root,name));
 for(const memo of memos){const old=new Date(Date.now()-3_700_000);utimesSync(memo,old,old);}
 toolchainIdentityV1(root,inner,environment);rustSysrootV1(root,inner,environment);
 expect(runs()).toBe(4);
 for(const memo of memos)writeFileSync(memo,"1\n"+readFileSync(memo,"utf8").split("\n").slice(1).join("\n"));
 toolchainIdentityV1(root,inner,environment);rustSysrootV1(root,inner,environment);
 expect(runs()).toBe(6);
 expect(toolchainIdentityV1(root,inner,{SEMIO_UNIT_CACHE_TOOLCHAIN:"stated"})).toBe("stated");
 expect(runs()).toBe(6);
});
