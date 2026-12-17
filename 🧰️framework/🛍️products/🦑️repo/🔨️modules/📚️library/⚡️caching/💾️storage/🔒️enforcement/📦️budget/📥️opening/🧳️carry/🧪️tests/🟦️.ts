/** 🧳️ Contract of the carried paths of a whole image retirement: what the ledger names as carried by the rust image survives the retirement of an oversize image and is put back by the opener that births it again, a cut copy is never restored and the byte bound keeps the Cargo home ahead of the unit outputs.
 * @see ../🟦️.ts */
import {afterAll,beforeAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {carriedPathsOfV1,carryClearWhileImageLivesV1,carryPathsBackV1,carryPathsOutV1,carryStashV1} from "../🟦️.ts";

let base="";
beforeAll(()=>{base=mkdtempSync(join(tmpdir(),"carry-"));});
afterAll(()=>{rmSync(base,{recursive:true,force:true});});

const tree=(root:string)=>JSON.parse(spawnSync("python3",["-I","-c","import os,sys,json\nr=sys.argv[1]\nout={}\nfor d,_,fs in os.walk(r):\n  for f in fs:\n    p=os.path.join(d,f);out[os.path.relpath(p,r)]=open(p).read()\nprint(json.dumps(out,sort_keys=True))",root],{encoding:"utf8"}).stdout) as Record<string,string>;
const fill=(root:string,files:Record<string,string>)=>{for(const [path,text] of Object.entries(files)){mkdirSync(join(root,path,".."),{recursive:true});writeFileSync(join(root,path),text);}};

const imageFiles={"cargo/home/bin/cargo":"binary","cargo/home/.semio-ready/a.json":"{}","cargo/home/.global-cache":"cache","u/o/unit":"unit","u/e/x":"e","u/l/lane/target":"derived","other/file":"x"};

test("the ledger names the Cargo home and the unit outputs as carried by the rust image and nothing else",()=>{
 expect(carriedPathsOfV1("rust")).toEqual(["cargo/home","u/o","u/e","u/a"]);
 expect(carriedPathsOfV1("graph")).toEqual([]);
});

test("retiring an oversize rust image keeps exactly its carried paths and the next birth gets them back",()=>{
 const directory=join(base,"b/r"),root=join(directory,"m");
 fill(root,imageFiles);
 expect(carryPathsOutV1(directory,root,carriedPathsOfV1("rust"))).toEqual(["cargo/home","u/o","u/e"]);
 expect(tree(carryStashV1(directory))).toEqual({"cargo/home/bin/cargo":"binary","cargo/home/.semio-ready/a.json":"{}","cargo/home/.global-cache":"cache","u/o/unit":"unit","u/e/x":"e"});
 rmSync(root,{recursive:true,force:true});
 mkdirSync(join(root,"cargo/home"),{recursive:true});
 expect(carryPathsBackV1(directory,root,carriedPathsOfV1("rust"))).toEqual(["cargo/home","u/o","u/e"]);
 expect(existsSync(carryStashV1(directory)),"the stash is dropped").toBe(false);
 expect(tree(root),"the lane and the unrelated file are recomputable and stay lost").toEqual({"cargo/home/bin/cargo":"binary","cargo/home/.semio-ready/a.json":"{}","cargo/home/.global-cache":"cache","u/o/unit":"unit","u/e/x":"e"});
});

test("carrying back never overwrites what the newborn image already holds",()=>{
 const directory=join(base,"b/q"),root=join(directory,"m");
 fill(root,imageFiles);carryPathsOutV1(directory,root,["cargo/home"]);
 rmSync(root,{recursive:true,force:true});fill(root,{"cargo/home/bin/cargo":"fresh"});
 expect(carryPathsBackV1(directory,root,["cargo/home"])).toEqual([]);
 expect(readFileSync(join(root,"cargo/home/bin/cargo"),"utf8")).toBe("fresh");
 expect(existsSync(carryStashV1(directory))).toBe(false);
});

test("the byte bound keeps the paths the ledger names first and skips what no longer fits",()=>{
 const directory=join(base,"b/s"),root=join(directory,"m");
 fill(root,{"cargo/home/bin/cargo":"1234","u/o/unit":"123456789"});
 expect(carryPathsOutV1(directory,root,["cargo/home","u/o"],6)).toEqual(["cargo/home"]);
});

test("an image without carried paths leaves no stash and a retirement without a stash restores nothing",()=>{
 const directory=join(base,"b/t"),root=join(directory,"m");
 mkdirSync(root,{recursive:true});
 expect(carryPathsOutV1(directory,root,carriedPathsOfV1("rust"))).toEqual([]);
 expect(existsSync(carryStashV1(directory))).toBe(false);
 expect(carryPathsBackV1(directory,root,carriedPathsOfV1("rust"))).toEqual([]);
});

test("an unfinished carry beside a living image is cleared, beside a retired image it is kept for the opener",()=>{
 const directory=join(base,"b/u"),root=join(directory,"m");
 fill(root,imageFiles);writeFileSync(join(directory,"fixed.dmg"),"image");
 expect(carryPathsOutV1(directory,root,carriedPathsOfV1("rust")).length).toBe(3);
 expect(carryClearWhileImageLivesV1(directory)).toBe(true);
 expect(existsSync(carryStashV1(directory))).toBe(false);
 expect(carryClearWhileImageLivesV1(directory),"nothing left to clear").toBe(false);
 carryPathsOutV1(directory,root,carriedPathsOfV1("rust"));rmSync(join(directory,"fixed.dmg"));
 expect(carryClearWhileImageLivesV1(directory)).toBe(false);
 expect(existsSync(carryStashV1(directory))).toBe(true);
});
