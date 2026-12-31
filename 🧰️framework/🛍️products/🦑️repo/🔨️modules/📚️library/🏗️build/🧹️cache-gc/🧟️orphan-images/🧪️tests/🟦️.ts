/** 🧟️ Contract: an image attached below the cache directory of the checkout whose file is gone is detached politely, by force only while no process holds it, and kept otherwise; a live or foreign image is never touched. The decision table equals an independent Python model. Scripted ports only: no test touches a real device.
 * @see ../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {ORPHAN_IMAGE_POLICY_V1,orphanImageAttachedV1,orphanImageVerdictV1,realOrphanImagePortsV1,sweepOrphanImagesV1,type OrphanImageAttachV1,type OrphanImagePortsV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const python=testPythonV1()??"python3",bools=[false,true],holderRows=["unknown","free","held"]as const;
const facts=bools.flatMap(inScope=>bools.flatMap(exists=>bools.flatMap(device=>holderRows.map(holders=>({inScope,exists,device,holders})))));

test("the policy equals the schema",()=>{expect(ORPHAN_IMAGE_POLICY_V1).toEqual(schema.policy);});

test("the decision table equals an independent Python model on every combination",()=>{
 const model=`import json,sys
rows=json.load(sys.stdin)
def verdict(f):
    if not f["inScope"]: return ["keep","out-of-scope"]
    if f["exists"]: return ["keep","image-live"]
    if not f["device"]: return ["keep","no-device"]
    if f["holders"]=="unknown": return ["keep","holders-unknown"]
    if f["holders"]=="held": return ["keep","held"]
    return ["detach","file-gone"]
print(json.dumps([verdict(row) for row in rows]))
`;
 const run=spawnSync(python,["-I","-c",model],{input:JSON.stringify(facts),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as string[][];
 facts.forEach((row,index)=>{const verdict=orphanImageVerdictV1(row);expect([verdict.action,verdict.reason],JSON.stringify(row)).toEqual(expected[index]);});
});

test("the attach table yields each image with its whole disk and mount points",()=>{
 const plist=["<plist><dict><key>images</key><array>",
  "<dict><key>image-path</key><string>/w/.cache/b/a &amp; b/fixed.dmg</string><key>system-entities</key><array><dict><key>dev-entry</key><string>/dev/disk5</string></dict><dict><key>dev-entry</key><string>/dev/disk5s1</string><key>mount-point</key><string>/Volumes/a</string></dict></array></dict>",
  "<dict><key>image-path</key><string>/x.dmg</string></dict>","</array></dict></plist>"].join("\n");
 expect(orphanImageAttachedV1(plist)).toEqual([{image:"/w/.cache/b/a & b/fixed.dmg",device:"/dev/disk5",mounts:["/Volumes/a"]},{image:"/x.dmg",device:undefined,mounts:[]}]);
 for(const text of ["",plist.slice(0,plist.length/2),"<plist><dict><key>framework</key><string>1</string></dict></plist>"])expect(orphanImageAttachedV1(text),text).toBeNull();
});

const attach=(name:string,disk:number):OrphanImageAttachV1=>({image:"/w/.cache/b/"+name+"/fixed.dmg",device:"/dev/disk"+disk,mounts:["/Volumes/"+name]});
const ports=(table:readonly OrphanImageAttachV1[],over:Partial<OrphanImagePortsV1>&{live?:readonly string[]},calls:string[]):OrphanImagePortsV1=>({
 attached:async()=>table,exists:path=>(over.live??[]).some(name=>path.includes("/"+name+"/")),
 holders:over.holders??(async()=>({kind:"free"as const})),detach:over.detach??(async(device,force)=>{calls.push(device+(force?" force":""));return true;}),
});

test("only attached images below the scope whose file is gone are swept: polite, forced, held",async()=>{
 const calls:string[]=[],table=[attach("live",2),attach("gone",3),attach("busy",4),attach("held",5),{image:"/elsewhere/fixed.dmg",device:"/dev/disk9",mounts:[]}];
 const rows=await sweepOrphanImagesV1("/w",ports(table,{live:["live"],detach:async(device,force)=>{calls.push(device+(force?" force":""));return device==="/dev/disk3"||force&&device==="/dev/disk4";},holders:async mounts=>mounts[0]==="/Volumes/held"?{kind:"held"as const,holders:[]}:{kind:"free"as const}},calls),{dryRun:false});
 expect(rows.map(row=>[row.device,row.result,row.reason])).toEqual([["/dev/disk3","detached","polite"],["/dev/disk4","forced","force"],["/dev/disk5","kept","held"]]);
 expect(calls).toEqual(["/dev/disk3","/dev/disk4","/dev/disk4 force"]);
});

test("a dry run, an unreadable table, a failed force and the limit keep the image",async()=>{
 const calls:string[]=[],gone=Array.from({length:18},(_,index)=>attach("g"+index,10+index));
 expect((await sweepOrphanImagesV1("/w",ports(gone.slice(0,1),{},calls),{dryRun:true})).map(row=>row.reason)).toEqual(["dry-run"]);
 expect(calls).toEqual([]);
 expect(await sweepOrphanImagesV1("/w",{...ports([],{},calls),attached:async()=>null},{dryRun:false})).toEqual([]);
 expect((await sweepOrphanImagesV1("/w",ports(gone.slice(0,1),{detach:async()=>false},calls),{dryRun:false})).map(row=>row.reason)).toEqual(["detach-failed"]);
 const limited=await sweepOrphanImagesV1("/w",ports(gone,{},calls),{dryRun:false});
 expect(limited.filter(row=>row.reason==="limit")).toHaveLength(2);expect(calls).toHaveLength(16);
});

test("the real port detaches a device only while a fresh table still lists it with the same image (a device number another image took over is never detached)",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"orphan-port-")),log=join(directory,"calls.log"),table=join(directory,"table.plist"),path=process.env.PATH,image=join(directory,".cache","b","n","fixed.dmg");
 const plist=(image:string,device:string)=>`<plist><dict><key>images</key><array><dict><key>image-path</key><string>${image}</string><key>system-entities</key><array><dict><key>dev-entry</key><string>${device}</string></dict></array></dict></array></dict></plist>`;
 writeFileSync(join(directory,"hdiutil"),`#!/bin/sh\necho "$@" >> '${log}'\nif [ "$1" = info ]; then cat '${table}'; fi\nexit 0\n`);chmodSync(join(directory,"hdiutil"),0o755);
 process.env.PATH=directory+":"+path;
 try{
  const port=realOrphanImagePortsV1();
  writeFileSync(table,plist("/Users/x/.cache/semio/cas.sparsebundle","/dev/disk22"));
  expect(await port.detach("/dev/disk22",false,image)).toBe(false);
  expect(await port.detach("/dev/disk22",true,image)).toBe(false);
  expect(readFileSync(log,"utf8").split("\n").filter(line=>line.startsWith("detach"))).toEqual([]);
  writeFileSync(table,plist(image,"/dev/disk22"));
  expect(await port.detach("/dev/disk22",false,image)).toBe(true);
  expect(readFileSync(log,"utf8").split("\n").filter(line=>line.startsWith("detach"))).toEqual(["detach /dev/disk22"]);
 }finally{process.env.PATH=path;rmSync(directory,{recursive:true,force:true});}
});

test("the CAS bundle is never swept, whatever the listing and the checkout root say (the root may be the home folder)",async()=>{
 const calls:string[]=[],cas={image:"/Users/x/.cache/semio/cas.sparsebundle",device:"/dev/disk30",mounts:["/Users/x/.cache/semio/cas"]},legacy={image:"/Users/x/.cache/semio/cas.dmg",device:"/dev/disk31",mounts:["/Users/x/.cache/semio/cas"]};
 for(const root of ["/Users/x","/Users/x/.cache/semio","/"]){
  const rows=await sweepOrphanImagesV1(root,ports([cas,legacy,attach("gone",3)],{live:[]},calls),{dryRun:false});
  expect(rows.every(row=>row.image.includes("/.cache/b/")||root!=="/Users/x")).toBe(true);
  expect(rows.some(row=>row.image.includes("cas."))).toBe(false);
 }
 expect(calls.some(call=>call==="/dev/disk30"||call==="/dev/disk31")).toBe(false);
});

test("birth mount siblings protect renamed live images",async()=>{
 const cases=JSON.parse(readFileSync(new URL("./🥾️birth.json",import.meta.url),"utf8")) as {image:string;mount:string;live:string;detaches:number}[];
 for(const c of cases){let detaches=0;await sweepOrphanImagesV1("/w",{attached:async()=>[{image:c.image,device:"/dev/disk2",mounts:[c.mount]}],exists:p=>p===c.live,holders:async()=>({kind:"free"as const}),detach:async()=>{detaches++;return true;}},{dryRun:false});expect(detaches,JSON.stringify(c)).toBe(c.detaches);}
});

test("a birth sibling appearing during holder checks prevents detach",async()=>{
 for(const after of [1,2]){let checks=0,detaches=0;const mount="/w/.cache/b/birth-003aa935ea79f9b25d1befa6/m";const rows=await sweepOrphanImagesV1("/w",{attached:async()=>[{image:"/w/.cache/b/r/fixed.dmg",device:"/dev/disk2",mounts:[mount]}],exists:p=>p.endsWith("/birth-003aa935ea79f9b25d1befa6/fixed.dmg")&&checks>=after,holders:async()=>{checks++;return{kind:"free"as const};},detach:async()=>{detaches++;return false;}},{dryRun:false});expect(detaches).toBe(after-1);expect(rows[0]?.reason).toBe("image-live");}
});
