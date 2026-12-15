/** 🔩️ Contract: the identity of a toolchain is the digest of its content, not of its `-vV` text: a changed byte in the compiler, its driver library or the standard library of a target is another toolchain, the digests agree with an independent Python derivation, and a unit that does not depend on the host (a WebAssembly library) sees only the standard library of its target.
 * @see ./🐍️oracle/🐍️.py */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {requireTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {cargoScratchBaseV1} from "../../🧪️tests/🏖️scratch/🟦️.ts";
import {toolchainContentDigestV1,toolchainContentV1,toolchainTargetDigestV1} from "../🟦️.ts";
import {neutralReleaseV1} from "../../🛰️fleet/🪪️identity/🟦️.ts";

const python=requireTestToolV1("python"),oracle=fileURLToPath(new URL("./🐍️oracle/🐍️.py",import.meta.url));
const files:Record<string,string>={"bin/rustc":"compiler","lib/librustc_driver-1.dylib":"driver","lib/libstd-9.dylib":"std dynamic","lib/rustlib/aarch64-apple-darwin/lib/libcore-1.rlib":"core mac","lib/rustlib/aarch64-apple-darwin/lib/self-contained/crt.o":"crt","lib/rustlib/wasm32-wasip2/lib/libcore-1.rlib":"core wasm","lib/rustlib/wasm32-wasip2/lib/libstd-1.rlib":"std wasm","lib/rustlib/etc/readme.txt":"x"};
const roots:string[]=[],made=(prefix:string):string=>{const path=mkdtempSync(join(cargoScratchBaseV1(),prefix));roots.push(path);return path;};
afterAll(()=>{for(const path of roots)rmSync(path,{recursive:true,force:true});});
function sysroot(change:Readonly<Record<string,string|undefined>>={}):{root:string;memo:string}{
 const root=made("toolchain-"),all={...files,...change};
 for(const [name,text] of Object.entries(all)){if(text===undefined)continue;const path=join(root,...name.split("/"));mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);}
 return{root,memo:join(root,"memo.json")};
}
const content=(row:{root:string;memo:string})=>toolchainContentV1(row.root,row.memo)!;
const host="aarch64-apple-darwin";
test("a toolchain is its content: any changed byte of the compiler, the driver or a standard library is another identity, the same files on another path are the same",()=>{
 const base=content(sysroot()),again=content(sysroot());
 expect(toolchainContentDigestV1(again,host)).toBe(toolchainContentDigestV1(base,host));
 for(const change of[{"bin/rustc":"compilen"},{"lib/librustc_driver-1.dylib":"drivex"},{"lib/rustlib/aarch64-apple-darwin/lib/libcore-1.rlib":"core max"},{"lib/rustlib/aarch64-apple-darwin/lib/self-contained/crt.o":"crx"}]){
  expect(toolchainContentDigestV1(content(sysroot(change)),host),JSON.stringify(change)).not.toBe(toolchainContentDigestV1(base,host));
 }
 expect(toolchainContentDigestV1(content(sysroot({"lib/rustlib/wasm32-wasip2/lib/libcore-1.rlib":"core wasx"})),host),"another target's library is not part of the host's identity").toBe(toolchainContentDigestV1(base,host));
 expect(toolchainContentDigestV1(undefined,host)).toBe("content:unavailable");
});

test("a unit that does not depend on the host sees only the standard library of its target: another compiler binary or driver on the worker is the same release, another library of that target is not",()=>{
 const target="wasm32-wasip2",base=content(sysroot());
 const release={text:"rustc x\nhost: "+host+"\n",host,digest:"d",neutral:"n",targets:base.targets};
 const other=content(sysroot({"bin/rustc":"another compiler","lib/librustc_driver-1.dylib":"another driver"}));
 expect(toolchainTargetDigestV1(other,target)).toBe(toolchainTargetDigestV1(base,target));
 expect(neutralReleaseV1({...release,targets:other.targets},target).digest).toBe(neutralReleaseV1(release,target).digest);
 const changed=content(sysroot({"lib/rustlib/wasm32-wasip2/lib/libstd-1.rlib":"std wasx"}));
 expect(neutralReleaseV1({...release,targets:changed.targets},target).digest).not.toBe(neutralReleaseV1(release,target).digest);
 expect(neutralReleaseV1({text:release.text,host,digest:"d",neutral:"n"},target).digest,"a release without content is as before").toBe("n");
});

test("the digests equal an independent Python derivation and a file is hashed once while it stays unchanged",()=>{
 const row=sysroot(),ours=content(row),run=spawnSync(python,["-I",oracle,row.root],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual({driver:ours.driver,targets:ours.targets});
 const before=Bun.file(row.memo).size;
 expect(toolchainContentV1(row.root,row.memo)).toEqual(ours);
 expect(Bun.file(row.memo).size).toBe(before);
 expect(toolchainContentV1(join(row.root,"missing"),row.memo)).toBeUndefined();
});

test("the toolchain of this machine is read: its compiler, driver and every installed target have a digest, twice the same",()=>{
 const run=spawnSync(process.env.SEMIO_TEST_RUSTC??"rustc",["--print","sysroot"],{encoding:"utf8"});
 if(run.status!==0)return;
 const root=run.stdout.trim(),memo=join(made("toolchain-memo-"),"memo.json"),first=toolchainContentV1(root,memo),second=toolchainContentV1(root,memo);
 expect(first).toBeDefined();expect(second).toEqual(first);
 expect(Object.keys(first!.targets).length).toBeGreaterThan(0);
 const answer=spawnSync(python,["-I",oracle,root],{encoding:"utf8"});expect(answer.status,answer.stderr).toBe(0);
 expect(JSON.parse(answer.stdout)).toEqual({driver:first!.driver,targets:first!.targets});
});
