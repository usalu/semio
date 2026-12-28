import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {noteSilentStoreV1} from "../🟦️.ts";
import texts from "../📖️texts.json";

const scratch=mkdtempSync(join(tmpdir(),"store-notice-"));
afterAll(()=>rmSync(scratch,{recursive:true,force:true}));
const checkout=(name:string,store:string)=>{const root=join(scratch,name);mkdirSync(join(root,".cache","f"),{recursive:true});writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({storeRoot:store}));return root;};
const said=(root:string,language?:string)=>{const lines:string[]=[];noteSilentStoreV1(root,{SEMIO_LANGUAGE:language},line=>lines.push(line));return lines;};

test("a store that answers, or no store, says nothing",()=>{
 expect(said(checkout("healthy",join(scratch,"store")),"en")).toEqual([]);
 expect(said(join(scratch,"never-joined"),"en")).toEqual([]);
});

(process.platform==="win32"?test.skip:test)("a store that never answers is named within a second, in the chosen language or in both",()=>{
 const store=join(scratch,"silent"),file=join(store,"v1","fleet","cache.json");
 mkdirSync(join(store,"v1","fleet"),{recursive:true});expect(spawnSync("mkfifo",[file]).status).toBe(0);
 const started=Date.now();
 expect(said(checkout("one",store),"de")).toEqual([texts.de]);
 expect(Date.now()-started).toBeLessThan(1000);
 expect(said(checkout("two",store))).toEqual([texts.en,texts.de]);
 spawnSync("sh",["-c",`: <> "$0"`,file]);
});
