/** 🈵️ Law: when the fleet content store refuses with 507 (or refuses to grow into its free-space reserve) the file runs here with the typed bilingual notice, and every later file of the window runs here without asking the remote store again. The 507 is a stub answer of the offload client. */
import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import type {offloadCheckoutTestV1} from "../../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts";
import {FLEET_STORE_FULL_NOTICE_V1,fleetStoreRefusalV1,fleetStoreRefusedV1} from "../../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🈵️store-refusal/🟦️.ts";
import {testFileTextV1} from "../../📖️texts/🟦️.ts";
import {createTestFileRemoteV1} from "../../🌐️remote/🟦️.ts";

const root=(()=>{for(const start of [dirname(fileURLToPath(import.meta.url)),process.cwd()]){let directory=start;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);if(existsSync(join(directory,"MODULE.bazel")))return directory;}throw Error("checkout root not found");})();
type Offload=typeof offloadCheckoutTestV1;
const memoRoot=mkdtempSync(join(tmpdir(),"semio-store-full-"));
afterAll(()=>{rmSync(memoRoot,{recursive:true,force:true});});
const input=(language:"en"|"de"="en")=>({language,notice:()=>{}});
const stub507=(calls:string[])=>(async(request:{file:string})=>{calls.push(request.file);return{kind:"local",reason:"infrastructure",detail:"Content store answered 507 for cas/0123: Insufficient storage: The store holds 42.02 GiB of its 41.75 GiB cap in force"};}) as unknown as Offload;

test("the refusal texts of the fleet store are recognised and nothing else is",()=>{
 expect(fleetStoreRefusalV1("Content store answered 507 for cas/ab: Insufficient storage")).toBe(true);
 expect(fleetStoreRefusalV1("The cache store would grow into its free-space reserve (74 GiB free)")).toBe(true);
 expect(fleetStoreRefusalV1("Content store answered 404 for cas/ab")).toBe(false);
 expect(fleetStoreRefusalV1("no response")).toBe(false);
});

test("a 507 runs the file here with the typed reason, and later files of the window do not ask the remote store again",async()=>{
 const calls:string[]=[],remote=(await createTestFileRemoteV1(root,{},{memoRoot,host:async()=>"wait",idle:async()=>3,offload:stub507(calls)}))!;
 expect(fleetStoreRefusedV1(memoRoot)).toBe(false);
 expect(await remote("a.ts",1000,input())).toEqual({kind:"local",reason:"fleet-store-full",detail:"",attempted:true});
 expect(fleetStoreRefusedV1(memoRoot)).toBe(true);
 for(const file of ["b.ts","c.ts","d.ts"])expect(await remote(file,1000,input())).toEqual({kind:"local",reason:"fleet-store-full",detail:"",attempted:true});
 expect(calls).toEqual(["a.ts"]);
});

test("the notice is typed and bilingual",()=>{
 expect(FLEET_STORE_FULL_NOTICE_V1).toEqual({en:"fleet store full; running locally",de:"Flottenspeicher voll; Lauf lokal"});
 expect(testFileTextV1("en","run.fleet-store-full",{file:"a.ts"})).toBe("[test-file] a.ts: fleet store full; running locally");
 expect(testFileTextV1("de","run.fleet-store-full",{file:"a.ts"})).toBe("[test-file] a.ts: Flottenspeicher voll; Lauf lokal");
});
