import {test,expect} from "bun:test";
import {attachCasVolumeV1,attachFixedImagesV1,danglingModulesV1,ensureFixedImageMarkersV1,fixedImagePolicyV1,fixedImagesNoticesV1,fixedImagesV1,mountedInV1} from "../🟨️.mjs";
import {lstatSync,readFileSync,mkdirSync,mkdtempSync,rmSync,statSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
const world=(names:readonly string[])=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"fixed-"));
 for(const name of names){const directory=join(root,".cache","b",name);mkdirSync(join(directory,"m"),{recursive:true});writeFileSync(join(directory,"fixed.dmg"),"x");writeFileSync(join(directory,"image.json"),JSON.stringify({ino:String(statSync(join(directory,"fixed.dmg"),{bigint:true}).ino)}));}
 return root;
};
const quiet={markers:()=>({created:[],present:[],failed:[]}),wedged:()=>false,stale:()=>[] as {device:string;pid:number}[],alive:()=>true,detachForce:()=>({ok:true,message:""}),sleep:()=>undefined};
const ports=(mounted:string[],calls:string[],fail?:string)=>({...quiet,mountTable:()=>mounted.map(mount=>"/dev/disk9s1 on "+mount+" (apfs, local)").join("\n"),attach:(mount:string,image:string)=>{calls.push(mount);if(fail&&mount.includes(fail))return{ok:false,message:"refused"};mounted.push(mount);return{ok:true,message:""};}});
test("every detached fixed image is attached, the dependency image first, and an attached one is left alone",()=>{
 const root=world(["r","d","c"]);
 try{
  expect(fixedImagesV1(root).map(row=>row.name)).toEqual(["d","c","r"]);
  const calls:string[]=[],mounted:string[]=[],first=attachFixedImagesV1(root,{platform:"darwin",ports:ports(mounted,calls)});
  expect(first.attached).toEqual(["d","c","r"]);expect(calls.map(call=>call.split("/").at(-2))).toEqual(["d","c","r"]);
  const again=attachFixedImagesV1(root,{platform:"darwin",ports:ports(mounted,calls)});
  expect(again.attached).toEqual([]);expect(again.present).toEqual(["d","c","r"]);expect(calls.length).toBe(3);
 }finally{rmSync(root,{recursive:true,force:true});}
});
test("a failed attach is reported in English and German, the others still attach, and a foreign image is refused",()=>{
 const root=world(["d","c"]);
 try{
  const calls:string[]=[],result=attachFixedImagesV1(root,{platform:"darwin",ports:ports([],calls,"/c/")});
  expect(result.attached).toEqual(["d"]);expect(result.failed.map(row=>row.name)).toEqual(["c"]);
  const lines=fixedImagesNoticesV1(result);expect(lines.length).toBe(2);expect(lines[0]).toContain("Attached");expect(lines[0]).toContain("angehängt");expect(lines[1]).toContain("konnte nicht angehängt werden");
  writeFileSync(join(root,".cache","b","c","image.json"),JSON.stringify({ino:"1"}));
  const foreign=attachFixedImagesV1(root,{platform:"darwin",ports:ports([],calls)});expect(foreign.failed.map(row=>row.name)).toEqual(["c"]);
  expect(attachFixedImagesV1(root,{platform:"darwin",only:["d"],ports:ports([],[])}).attached).toEqual(["d"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});
test("other platforms keep their caches in plain directories and attach nothing",()=>{
 const root=world(["d"]),calls:string[]=[];
 try{for(const platform of["linux","win32"])expect(attachFixedImagesV1(root,{platform,ports:ports([],calls)})).toEqual({attached:[],present:[],failed:[],forced:[],retries:[]});expect(calls).toEqual([]);}finally{rmSync(root,{recursive:true,force:true});}
});
test("a node_modules link without a target is the sign of a detached dependency image",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"dangling-"));
 try{
  expect(danglingModulesV1(root)).toBe(false);
  symlinkSync(join(root,"gone"),join(root,"node_modules"));expect(danglingModulesV1(root)).toBe(true);
  rmSync(join(root,"node_modules"));mkdirSync(join(root,"target"));symlinkSync(join(root,"target"),join(root,"node_modules"));expect(danglingModulesV1(root)).toBe(false);
  expect(mountedInV1("/dev/x on /a/m (apfs)","/a/m")).toBe(true);expect(mountedInV1("/dev/x on /a/mm (apfs)","/a/m")).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});
import {fixedImageCodeV1} from "../🟨️.mjs";
import cases from "./🔣️.json" with {type:"json"};
import {spawnSync} from "node:child_process";
const oracle=JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"}).stdout) as {codes:string[];runs:{attached:boolean;failed:string|null;retries:number;forced:string[];sleeps:number[]}[]};
test("the typed code of a failed attach equals an independent Python reading of the declared policy",()=>{
 cases.codes.forEach((row,index)=>expect<string>(fixedImageCodeV1(row.ran),JSON.stringify(row)).toBe(oracle.codes[index]!));
 expect(oracle.codes).toEqual(cases.codes.map(row=>row.code));
});
test("a busy or hung attach is retried with the declared back-off, only stale attachments of dead owners are force-detached, a refusal is not retried, and a late attach counts",()=>{
 cases.runs.forEach((row,index)=>{
  const root=world(["d"]);
  try{
   const sleeps:number[]=[],forced:string[]=[],said:string[]=[],mounted:string[]=[];let step=0;
   const result=attachFixedImagesV1(root,{platform:"darwin",only:["d"],say:line=>said.push(line),ports:{
    mountTable:()=>mounted.map(mount=>"/dev/disk9s1 on "+mount+" (apfs, local)").join("\n"),
    attach:(mount:string)=>{const next=row.script[Math.min(step++,row.script.length-1)] as {ok?:boolean;message?:string;timedOut?:boolean;mountsAfter?:boolean};if(next.ok||next.mountsAfter)mounted.push(mount);return{ok:next.ok===true,message:next.message??"",timedOut:next.timedOut===true};},
    stale:()=>row.stale,alive:(pid:number)=>!(row.dead as number[]).includes(pid),detachForce:(device:string)=>{forced.push(device);return{ok:true,message:""};},sleep:(milliseconds:number)=>{sleeps.push(milliseconds);}}});
   const expected=oracle.runs[index]!;
   expect(result.attached.length===1,row.name).toBe(expected.attached);
   expect<string|null>(result.failed[0]?.code??null,row.name).toBe(expected.failed);
   expect(result.retries.length,row.name).toBe(expected.retries);expect(forced,row.name).toEqual(expected.forced);expect(sleeps,row.name).toEqual(expected.sleeps);
   expect(said.length,"every retry and forced detach is said once").toBe(expected.retries+expected.forced.length);
   const lines=fixedImagesNoticesV1(result);
   for(const line of lines)expect(line).toContain(" / ");
   if(expected.failed==="attach-timeout"){expect(lines.at(-1)).toContain("attach-timeout");expect(lines.at(-1)).toContain(String(fixedImagePolicyV1.attachTimeoutMilliseconds/1000));}
  }finally{rmSync(root,{recursive:true,force:true});}
 });
});

test("after one attach hit its timeout the later attempts use the reliable primitive, and the system call kills its child at the timeout",()=>{
 const root=world(["d"]),seen:boolean[]=[];let step=0;
 const result=attachFixedImagesV1(root,{platform:"darwin",ports:{...quiet,mountTable:()=>"",attach:(_mount:string,_image:string,fallback?:boolean)=>{seen.push(fallback===true);return step++<1?{ok:false,timedOut:true,message:"timed out"}:{ok:true,message:""};}}});
 expect(result.attached).toEqual(["d"]);
 expect(seen).toEqual([false,true]);
 expect(readFileSync(new URL("../🟨️.mjs",import.meta.url),"utf8")).toContain('killSignal:"SIGKILL"');
});

test("a StorageKit daemon that does not answer sends the first attach straight to the reliable primitive, a healthy one does not",()=>{
 for(const wedged of[true,false]){
  const root=world(["d"]),seen:boolean[]=[];
  attachFixedImagesV1(root,{platform:"darwin",ports:{...quiet,wedged:()=>wedged,mountTable:()=>"",attach:(_m:string,_i:string,fallback?:boolean)=>{seen.push(fallback===true);return{ok:true,message:""};}}});
  expect(seen,String(wedged)).toEqual([wedged]);
 }
});

import silence from "../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🤫️silence/🧬️schema/🔣️.json" with {type:"json"};
test("every mounted image, attached now or already present, gets the declared markers, and the list equals the one of the native image storage",()=>{
 const root=world(["d","c"]);
 try{
  expect([...fixedImagePolicyV1.markers]).toEqual(silence.definitions.Protocol.const.markers);
  const marked:string[]=[],mounted:string[]=[],base=ports(mounted,[]);
  const spy={...base,markers:(mount:string)=>{marked.push(mount.split("/").at(-2)!);}};
  attachFixedImagesV1(root,{platform:"darwin",ports:{...spy,attach:(mount:string)=>{mounted.push(mount);return{ok:true,message:""};}}});
  expect(marked.sort()).toEqual(["c","d"]);
  marked.length=0;attachFixedImagesV1(root,{platform:"darwin",ports:spy});
  expect(marked.sort()).toEqual(["c","d"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});
test("the markers are created below a volume root idempotently, an independent reader sees them, and a foreign entry is reported by code instead of thrown",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"markers-"));
 try{
  const first=ensureFixedImageMarkersV1(root);expect(first).toEqual({created:[...fixedImagePolicyV1.markers],present:[],failed:[]});
  expect(ensureFixedImageMarkersV1(root)).toEqual({created:[],present:[...fixedImagePolicyV1.markers],failed:[]});
  const seen=JSON.parse(spawnSync("/usr/bin/python3",["-I","-c","import os,sys,json\nr=sys.argv[1]\nprint(json.dumps([[m,os.path.isfile(os.path.join(r,m)),os.path.getsize(os.path.join(r,m))] for m in json.loads(sys.argv[2])]))",root,JSON.stringify(fixedImagePolicyV1.markers)],{encoding:"utf8"}).stdout);
  expect(seen).toEqual(fixedImagePolicyV1.markers.map((marker:string)=>[marker,true,0]));
  expect(lstatSync(join(root,".fseventsd")).mode&0o777).toBe(0o755);
  expect(ensureFixedImageMarkersV1(join(root,"absent")).failed.map(row=>row.code)).toEqual(["ENOENT"]);
  const blocked=join(root,"blocked");mkdirSync(join(blocked,".metadata_never_index"),{recursive:true});
  expect(ensureFixedImageMarkersV1(blocked)).toEqual({created:[".fseventsd/no_log"],present:[],failed:[{path:".metadata_never_index",code:"EEXIST"}]});
 }finally{rmSync(root,{recursive:true,force:true});}
});
import {realpathSync} from "node:fs";
test("a snapshot lane whose cache partitions are links to the live checkout finds its images mounted at their real mount points and attaches nothing",()=>{
 const live=world(["n"]),lane=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"lane-"));
 try{
  mkdirSync(join(lane,".cache","b"),{recursive:true});symlinkSync(join(live,".cache","b","n"),join(lane,".cache","b","n"));
  const calls:string[]=[],mounted=[join(realpathSync(live),".cache","b","n","m")];
  const result=attachFixedImagesV1(lane,{platform:"darwin",ports:ports(mounted,calls)});
  expect(result.present).toEqual(["n"]);expect(result.attached).toEqual([]);expect(calls).toEqual([]);
 }finally{rmSync(live,{recursive:true,force:true});rmSync(lane,{recursive:true,force:true});}
});
import {readOnlyInV1} from "../🟨️.mjs";
test("a read-only mount is detected from the mount table flags, detached and attached read-write; a dirty volume is repaired first; a busy or unrepairable one fails typed",()=>{
 const flags="/dev/disk19s1 on {m} (apfs, local, nodev, nosuid, read-only, journaled, nobrowse)",rw="/dev/disk19s1 on {m} (apfs, local, nodev, nosuid, journaled, nobrowse)";
 expect(readOnlyInV1(flags.replace("{m}","/a/m"),"/a/m")).toBe(true);expect(readOnlyInV1(rw.replace("{m}","/a/m"),"/a/m")).toBe(false);expect(readOnlyInV1(flags.replace("{m}","/a/mm"),"/a/m")).toBe(false);
 const scenario=(options:{attachedReadOnly:number;detachOk?:boolean;repairOk?:boolean})=>{
  const root=world(["r"]),calls:string[]=[],said:string[]=[];let mounted=true,readOnly=true,attaches=0;
  const mountOf=()=>{const real=join(realpathSync(root),".cache","b","r","m");return mounted?(readOnly?flags:rw).replace("{m}",real):"";};
  const fake={...quiet,mountTable:mountOf,detach:()=>{calls.push("detach");if(options.detachOk===false)return{ok:false,message:"Resource busy"};mounted=false;return{ok:true,message:""};},repair:()=>{calls.push("repair");readOnly=false;return{ok:options.repairOk!==false,message:"fsck failed"};},attach:()=>{calls.push("attach");attaches++;mounted=true;readOnly=attaches<=options.attachedReadOnly&&!calls.includes("repair");return{ok:true,message:""};}};
  try{return{result:attachFixedImagesV1(root,{platform:"darwin",say:line=>said.push(line),ports:fake}),calls,said};}finally{rmSync(root,{recursive:true,force:true});}
 };
 const clean=scenario({attachedReadOnly:0});
 expect(clean.calls).toEqual(["detach","attach"]);expect(clean.result.attached).toEqual(["r"]);expect(clean.said[0]).toContain("read-only");expect(clean.said[0]).toContain("schreibgeschützt");
 const dirty=scenario({attachedReadOnly:1});
 expect(dirty.calls).toEqual(["detach","attach","detach","repair","attach"]);expect(dirty.result.attached).toEqual(["r"]);expect(dirty.said.some(line=>line.includes("fsck_apfs -y"))).toBe(true);
 const busy=scenario({attachedReadOnly:0,detachOk:false});
 expect(busy.calls).toEqual(["detach"]);expect(busy.result.failed.map(row=>row.code)).toEqual(["attach-readonly"]);expect(fixedImagesNoticesV1(busy.result)[0]).toContain("beschreibbar");
 const broken=scenario({attachedReadOnly:1,repairOk:false});
 expect(broken.result.failed.map(row=>row.code)).toEqual(["attach-readonly"]);expect(broken.result.attached).toEqual([]);
});
test("a read-only image is left as it is when the caller asks to keep it",()=>{
 const root=world(["r"]),calls:string[]=[];
 try{
  const real=join(realpathSync(root),".cache","b","r","m"),table="/dev/x on "+real+" (apfs, read-only, journaled)";
  const result=attachFixedImagesV1(root,{platform:"darwin",keepReadOnly:true,ports:{...quiet,mountTable:()=>table,detach:()=>{calls.push("detach");return{ok:true,message:""};},repair:()=>({ok:true,message:""}),attach:()=>({ok:true,message:""})}});
  expect(result.present).toEqual(["r"]);expect(calls).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the elastic CAS volume is attached by the same opener: its store root is asked, other platforms never are, and a refusal or throw is a failure said in English and German",async()=>{
 const home=mkdtempSync(join(tmpdir(),"cas-home-")),asked:string[]=[],lines:string[]=[];
 try{
  const root=join(home,".cache","semio","cas"),heal=(outcome:"absent"|"mounted"|"healed"|"failed")=>async(given:string)=>{asked.push(given);return outcome;};
  expect(await attachCasVolumeV1(home,{platform:"linux",heal:heal("healed"),say:line=>lines.push(line)})).toBe("absent");expect(asked).toEqual([]);
  expect(await attachCasVolumeV1(home,{platform:"darwin",heal:heal("healed"),say:line=>lines.push(line)})).toBe("healed");expect(asked).toEqual([root]);
  expect(await attachCasVolumeV1(home,{platform:"darwin",heal:heal("mounted"),say:line=>lines.push(line)})).toBe("mounted");
  expect(await attachCasVolumeV1(home,{platform:"darwin",heal:heal("absent"),say:line=>lines.push(line)})).toBe("absent");
  expect(await attachCasVolumeV1(home,{platform:"darwin",heal:heal("failed"),say:line=>lines.push(line)})).toBe("failed");
  expect(await attachCasVolumeV1(home,{platform:"darwin",heal:async()=>{throw Error("boom");},say:line=>lines.push(line)})).toBe("failed");
  const said=lines.join("\n");expect(said).toContain("boom");expect(said).toContain("CAS volume");expect(said).toContain("CAS-Volume");
 }finally{rmSync(home,{recursive:true,force:true});}
});
