/** 🧟️ Contract: an image attached below the cache directory of the checkout whose file is gone is detached politely, by force only while no process holds it, and kept otherwise; a live or foreign image is never touched. The decision table equals an independent Python model. Scripted ports only: no test touches a real device.
 * @see ../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {ORPHAN_IMAGE_POLICY_V1,orphanImageAttachedV1,orphanImageVerdictV1,sweepOrphanImagesV1,type OrphanImageAttachV1,type OrphanImagePortsV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const python=testPythonV1()??"python3",bools=[false,true],holderRows=[null,0,2];
const facts=bools.flatMap(inScope=>bools.flatMap(exists=>bools.flatMap(device=>holderRows.map(holders=>({inScope,exists,device,holders})))));

test("the policy equals the schema",()=>{expect(ORPHAN_IMAGE_POLICY_V1).toEqual(schema.policy);});

test("the decision table equals an independent Python model on every combination",()=>{
 const model=`import json,sys
rows=json.load(sys.stdin)
def verdict(f):
    if not f["inScope"]: return ["keep","out-of-scope"]
    if f["exists"]: return ["keep","image-live"]
    if not f["device"]: return ["keep","no-device"]
    if f["holders"] is None: return ["keep","holders-unknown"]
    if f["holders"]>0: return ["keep","held"]
    return ["detach","file-gone"]
print(json.dumps([verdict(row) for row in rows]))
`;
 const run=spawnSync(python,["-I","-c",model],{input:JSON.stringify(facts),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as string[][];
 facts.forEach((row,index)=>{const verdict=orphanImageVerdictV1(row);expect([verdict.action,verdict.reason],JSON.stringify(row)).toEqual(expected[index]);});
});

test("the attach table yields each image with its whole disk and mount points",()=>{
 const plist=["<plist><array>",
  "<dict><key>image-path</key><string>/w/.cache/b/a &amp; b/fixed.dmg</string><key>system-entities</key><array><dict><key>dev-entry</key><string>/dev/disk5</string></dict><dict><key>dev-entry</key><string>/dev/disk5s1</string><key>mount-point</key><string>/Volumes/a</string></dict></array></dict>",
  "<dict><key>image-path</key><string>/x.dmg</string></dict>","</array></plist>"].join("\n");
 expect(orphanImageAttachedV1(plist)).toEqual([{image:"/w/.cache/b/a & b/fixed.dmg",device:"/dev/disk5",mounts:["/Volumes/a"]},{image:"/x.dmg",device:undefined,mounts:[]}]);
});

const attach=(name:string,disk:number):OrphanImageAttachV1=>({image:"/w/.cache/b/"+name+"/fixed.dmg",device:"/dev/disk"+disk,mounts:["/Volumes/"+name]});
const ports=(table:readonly OrphanImageAttachV1[],over:Partial<OrphanImagePortsV1>&{live?:readonly string[]},calls:string[]):OrphanImagePortsV1=>({
 attached:async()=>table,exists:path=>(over.live??[]).some(name=>path.includes("/"+name+"/")),
 holders:over.holders??(async()=>0),detach:over.detach??(async(device,force)=>{calls.push(device+(force?" force":""));return true;}),
});

test("only attached images below the scope whose file is gone are swept: polite, forced, held",async()=>{
 const calls:string[]=[],table=[attach("live",2),attach("gone",3),attach("busy",4),attach("held",5),{image:"/elsewhere/fixed.dmg",device:"/dev/disk9",mounts:[]}];
 const rows=await sweepOrphanImagesV1("/w",ports(table,{live:["live"],detach:async(device,force)=>{calls.push(device+(force?" force":""));return device==="/dev/disk3"||force&&device==="/dev/disk4";},holders:async mounts=>mounts[0]==="/Volumes/held"?1:0},calls),{dryRun:false});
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
