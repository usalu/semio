import {expect,test} from "bun:test";
import {mkdtempSync,readFileSync,realpathSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {isDiskWatermarkDispatcherV1} from "../🟦️.ts";
import {nativeRepoEntryV1,publishDiskWatermarkDispatcherV1,verifiedRepoDispatcherV1} from "../🔌️real/🟦️.ts";

test("a warden without a verified dispatcher publishes a typed finding instead of refusing silently",()=>{
 const directory=mkdtempSync(join(realpathSync(tmpdir()),"dispatcher-")),real=join(directory,"repo");writeFileSync(real,"");
 expect(verifiedRepoDispatcherV1({SEMIO_REPO_BINARY:real},()=>undefined)).toBe(real);
 expect(verifiedRepoDispatcherV1({SEMIO_REPO_BINARY:join(directory,"gone")},()=>real)).toBe(real);
 expect(verifiedRepoDispatcherV1({},()=>undefined)).toBeUndefined();
 const missing=publishDiskWatermarkDispatcherV1(directory,undefined,()=>1000);
 expect(missing).toEqual({version:1,atMs:1000,finding:"dispatcher-missing"});
 expect(isDiskWatermarkDispatcherV1(JSON.parse(readFileSync(join(directory,"disk-watermark.dispatcher.json"),"utf8")))).toBe(true);
 const present=publishDiskWatermarkDispatcherV1(directory,real,()=>2000);
 expect(present).toEqual({version:1,atMs:2000,dispatcher:real});
 expect(isDiskWatermarkDispatcherV1({version:1,atMs:1,finding:"other"})).toBe(false);
});

test("a warden that arrived without the launcher that sets the variable still finds the native entry",()=>{
 const entry=nativeRepoEntryV1();
 expect(entry===undefined||typeof entry==="string").toBe(true);
 const found=verifiedRepoDispatcherV1({},()=>entry);
 expect(found===undefined||found===entry).toBe(true);
 expect(verifiedRepoDispatcherV1({},()=>"/native/repo",path=>path==="/native/repo")).toBe("/native/repo");
});
