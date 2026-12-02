import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {landCloneTreeV1,landUpdateTreeV1} from "../../🪟️overlay/🟦️.ts";

const oracle=join(import.meta.dir,"🐍️tree-digest.py");
const digest=(folder:string):string=>spawnSync("python3",["-I",oracle,folder],{encoding:"utf8"}).stdout.trim();
const put=(root:string,path:string,text:string,time?:number):void=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);if(time!==undefined)utimesSync(join(root,path),time,time);};
const scratch=(body:(directory:string)=>Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"land-update-"));try{await body(directory);}finally{rmSync(directory,{recursive:true,force:true});}};

test("an updated clone equals a fresh clone of the changed live tree (python digest) and re-clones only what differs",scratch(async directory=>{
 const live=join(directory,"live"),clone=join(directory,"clone"),fresh=join(directory,"fresh");
 put(live,"a/one.ts","export const one=1;\n",1000);put(live,"a/b/two.ts","export const two=2;\n",1000);put(live,"c/three.ts","3\n",1000);put(live,"c/gone.ts","x\n",1000);
 symlinkSync("a/one.ts",join(live,"link"));
 await landCloneTreeV1(live,clone);
 put(live,"a/one.ts","export const one=10;\n",2000);put(live,"a/b/new.ts","new\n",2000);rmSync(join(live,"c/gone.ts"));rmSync(join(live,"link"));symlinkSync("c/three.ts",join(live,"link"));
 put(clone,"c/extra.ts","stale\n");
 const inode=(path:string)=>lstatSync(path).ino;
 const untouched=inode(join(clone,"a/b/two.ts")),touched=inode(join(clone,"a/one.ts"));
 await landUpdateTreeV1(live,clone);
 await landCloneTreeV1(live,fresh);
 expect(digest(clone)).toBe(digest(fresh));
 expect(JSON.parse(digest(clone)).length).toBeGreaterThan(5);
 expect(inode(join(clone,"a/b/two.ts"))).toBe(untouched);
 expect(inode(join(clone,"a/one.ts"))).not.toBe(touched);
 expect(existsSync(join(clone,"c/extra.ts"))).toBe(false);
 expect(readFileSync(join(clone,"a/one.ts"),"utf8")).toBe("export const one=10;\n");
}));

test("a second update of an unchanged tree writes nothing: every inode stays",scratch(async directory=>{
 const live=join(directory,"live"),clone=join(directory,"clone");
 for(let index=0;index<20;index++)put(live,`d${index%4}/f${index}.ts`,`${index}\n`,1000);
 await landCloneTreeV1(live,clone);
 const before=digest(clone),inodes=Array.from({length:20},(_,index)=>lstatSync(join(clone,`d${index%4}/f${index}.ts`)).ino);
 await landUpdateTreeV1(live,clone);
 expect(digest(clone)).toBe(before);
 expect(Array.from({length:20},(_,index)=>lstatSync(join(clone,`d${index%4}/f${index}.ts`)).ino)).toEqual(inodes);
}));

test("a missing clone is cloned whole and a cancelled update refuses",scratch(async directory=>{
 const live=join(directory,"live"),clone=join(directory,"clone");put(live,"x/y.ts","1\n");
 await landUpdateTreeV1(live,clone);
 expect(digest(clone)).toBe(digest(live));
 const stop=new AbortController();stop.abort();
 await expect(landUpdateTreeV1(live,clone,stop.signal)).rejects.toThrow();
}));
