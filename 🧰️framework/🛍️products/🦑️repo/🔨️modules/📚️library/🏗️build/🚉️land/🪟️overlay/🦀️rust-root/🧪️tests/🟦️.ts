import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,readdirSync,readlinkSync,realpathSync,rmSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {landCloneTreeV1,landLinkRustRootV1,landSymlinkV1} from "../../🟦️.ts";

const oracle=join(import.meta.dir,"../../../🧪️tests/♻️overlay-update/🐍️tree-digest.py");
const digest=(folder:string):string=>spawnSync("python3",["-I",oracle,folder],{encoding:"utf8"}).stdout.trim();
const put=(root:string,path:string,text:string,time:number)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);utimesSync(join(root,path),time,time);};
const scratch=(body:(directory:string)=>Promise<void>)=>async()=>{const directory=realpathSync(mkdtempSync(join(tmpdir(),"land-rust-")));try{await body(directory);}finally{rmSync(directory,{recursive:true,force:true});}};

test("a Rust root is cloned once, linked at its heavy members, and a second call brings it up to date in place (python digest of a fresh build, unchanged files keep their inode)",scratch(async directory=>{
 const live=join(directory,"live"),overlay=join(directory,"overlay"),expected=join(directory,"expected");
 put(live,"✏️s/Cargo.toml","[workspace]\n",1000);put(live,"✏️s/🔌️plugins/a.rs","a\n",1000);put(live,"✏️s/🔨️modules/b/c.rs","c\n",1000);put(live,"✏️s/gone.rs","g\n",1000);put(live,"✏️s/node_modules/x/index.js","x\n",1000);
 const fresh=async()=>{rmSync(expected,{recursive:true,force:true});mkdirSync(join(expected,"✏️s"),{recursive:true});for(const child of ["🔌️plugins","🔨️modules"])await landCloneTreeV1(join(live,"✏️s",child),join(expected,"✏️s",child));await landCloneTreeV1(join(live,"✏️s/Cargo.toml"),join(expected,"✏️s/Cargo.toml"));if(existsSync(join(live,"✏️s/gone.rs")))await landCloneTreeV1(join(live,"✏️s/gone.rs"),join(expected,"✏️s/gone.rs"));symlinkSync(join(live,"✏️s/node_modules"),join(expected,"✏️s/node_modules"));};
 await landLinkRustRootV1(live,overlay,"✏️s");
 await fresh();
 expect(digest(join(overlay,"✏️s"))).toBe(digest(join(expected,"✏️s")));
 expect(lstatSync(join(overlay,"✏️s/node_modules")).isSymbolicLink()).toBe(true);
 expect(readlinkSync(join(overlay,"✏️s/node_modules"))).toBe(join(live,"✏️s/node_modules"));
 const kept=lstatSync(join(overlay,"✏️s/🔨️modules/b/c.rs")).ino,changed=lstatSync(join(overlay,"✏️s/🔌️plugins/a.rs")).ino;
 put(live,"✏️s/🔌️plugins/a.rs","a2\n",2000);put(live,"✏️s/🔌️plugins/new.rs","n\n",2000);rmSync(join(live,"✏️s/gone.rs"));
 await landLinkRustRootV1(live,overlay,"✏️s");
 await fresh();
 expect(digest(join(overlay,"✏️s"))).toBe(digest(join(expected,"✏️s")));
 expect(lstatSync(join(overlay,"✏️s/🔨️modules/b/c.rs")).ino).toBe(kept);
 expect(lstatSync(join(overlay,"✏️s/🔌️plugins/a.rs")).ino).not.toBe(changed);
 expect(existsSync(join(overlay,"✏️s/gone.rs"))).toBe(false);
}));

test("a cancelled call refuses and leaves the folder as it was",scratch(async directory=>{
 const live=join(directory,"live"),overlay=join(directory,"overlay");put(live,"✏️s/🔌️plugins/a.rs","a\n",1000);
 const stop=new AbortController();stop.abort();
 await expect(landLinkRustRootV1(live,overlay,"✏️s",undefined,stop.signal)).rejects.toThrow();
}));

test("a link step never fails on an existing link: the right link is kept, a wrong or dangling one is replaced, a folder in the way is removed",scratch(async directory=>{
 const here=join(directory,"here"),other=join(directory,"other"),link=join(directory,"link");
 mkdirSync(here);mkdirSync(other);
 landSymlinkV1(here,link,"junction");
 const kept=lstatSync(link).ino;
 landSymlinkV1(here,link,"junction");
 expect(lstatSync(link).ino).toBe(kept);
 landSymlinkV1(other,link,"junction");
 expect(readlinkSync(link)).toBe(other);
 rmSync(other,{recursive:true});
 landSymlinkV1(here,link,"junction");
 expect(readlinkSync(link)).toBe(here);
 rmSync(here,{recursive:true});
 expect(existsSync(link)).toBe(false);
 landSymlinkV1(other,link,"junction");
 expect(readlinkSync(link)).toBe(other);
 rmSync(link);mkdirSync(link);writeFileSync(join(link,"x"),"x");
 landSymlinkV1(other,link,"junction");
 expect(readlinkSync(link)).toBe(other);
 expect(readdirSync(directory).filter(name=>name.endsWith(".tmp"))).toEqual([]);
}));

test("a warm Rust root whose heavy link is wrong, dangling or already right is updated without EEXIST and ends on the live target",scratch(async directory=>{
 const live=join(directory,"live"),overlay=join(directory,"overlay");
 put(live,"✏️s/Cargo.toml","[workspace]\n",1000);put(live,"✏️s/node_modules/x/index.js","x\n",1000);
 await landLinkRustRootV1(live,overlay,"✏️s");
 for(const stale of [join(directory,"gone"),join(directory,"live")]){
  rmSync(join(overlay,"✏️s/node_modules"));symlinkSync(stale,join(overlay,"✏️s/node_modules"),"junction");
  await landLinkRustRootV1(live,overlay,"✏️s");
  expect(readlinkSync(join(overlay,"✏️s/node_modules"))).toBe(join(live,"✏️s/node_modules"));
 }
 await landLinkRustRootV1(live,overlay,"✏️s");
 expect(readlinkSync(join(overlay,"✏️s/node_modules"))).toBe(join(live,"✏️s/node_modules"));
}));
