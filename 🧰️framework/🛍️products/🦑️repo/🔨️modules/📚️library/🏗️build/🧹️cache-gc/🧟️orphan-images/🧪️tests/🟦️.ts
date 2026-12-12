/** 🧟️ Contract: an attached cache image of the checkout whose file is gone is detached (politely, then by force), a live image, a held volume and a foreign image are never touched.
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import{mkdtempSync,rmSync,mkdirSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{orphanImageAttachedV1,orphanImageVerdictV1,realOrphanImagePortsV1,sweepOrphanImagesV1,ORPHAN_IMAGE_POLICY_V1 as P,type OrphanImagePortsV1}from"../🟦️.ts";

const plist=`<dict><key>images</key><array>
<dict><key>image-path</key><string>/w/.cache/b/r/fixed.dmg</string><key>system-entities</key><array><dict><key>dev-entry</key><string>/dev/disk6</string></dict><dict><key>dev-entry</key><string>/dev/disk7</string><key>mount-point</key><string>/w/.cache/b/r/m</string></dict></array></dict>
<dict><key>image-path</key><string>/Library/Dev &amp; Sim/x.dmg</string><key>system-entities</key><array><dict><key>dev-entry</key><string>/dev/disk40</string></dict></array></dict>
</array></dict>`;

test("the attach table gives the image path, the whole disk and the mount points, unescaped",()=>{
 expect(orphanImageAttachedV1(plist)).toEqual([{image:"/w/.cache/b/r/fixed.dmg",device:"/dev/disk6",mounts:["/w/.cache/b/r/m"]},{image:"/Library/Dev & Sim/x.dmg",device:"/dev/disk40",mounts:[]}]);
});

test("law: the verdict follows the decision table, as an independent model says",()=>{
 const cases:{inScope:boolean;exists:boolean;device:boolean;holders:number|null}[]=[];
 for(const inScope of[true,false])for(const exists of[true,false])for(const device of[true,false])for(const holders of[null,0,2])cases.push({inScope,exists,device,holders});
 const run=Bun.spawnSync(["python3","-I","-c",`import json,sys
out=[]
for c in json.loads(sys.stdin.read()):
    if not c["inScope"]: r="keep:out-of-scope"
    elif c["exists"]: r="keep:image-live"
    elif not c["device"]: r="keep:no-device"
    elif c["holders"] is None: r="keep:holders-unknown"
    elif c["holders"]>0: r="keep:held"
    else: r="detach:file-gone"
    out.append(r)
print(json.dumps(out))`],{stdin:new TextEncoder().encode(JSON.stringify(cases))});
 const expected=JSON.parse(run.stdout.toString()) as string[];
 expect(cases.map(row=>{const v=orphanImageVerdictV1(row);return`${v.action}:${v.reason}`;})).toEqual(expected);
});

const world=(table:readonly {image:string;device?:string;mounts?:string[]}[],options:{live?:string[];holders?:Record<string,number|null>;polite?:boolean;force?:boolean;holdersAfter?:number|null}={})=>{
 const calls:string[]=[];let probes=0;
 const ports:OrphanImagePortsV1={
  attached:async()=>table.map(row=>({image:row.image,device:"device" in row?row.device:"/dev/disk"+(table.indexOf(row)+10),mounts:row.mounts??[row.image+".m"]})),
  exists:path=>options.live?.includes(path)??false,
  holders:async mounts=>{probes++;return probes>1&&options.holdersAfter!==undefined?options.holdersAfter:(options.holders!==undefined&&mounts[0]! in options.holders?options.holders[mounts[0]!]!:0);},
  detach:async(device,force)=>{calls.push((force?"force ":"polite ")+device);return force?options.force??true:options.polite??true;},
 };
 return{ports,calls};
};

test("a gone image is detached politely; a failed polite detach is forced when no holder appeared; live, foreign, held and unreadable-holder images stay",async()=>{
 const root="/w",gone=`${root}/.cache/b/r/fixed.dmg`,live=`${root}/.cache/b/p/fixed.dmg`,foreign="/Library/x.dmg",held=`${root}/.cache/b/g/fixed.dmg`,blind=`${root}/.cache/b/n/fixed.dmg`;
 const a=world([{image:gone},{image:live},{image:foreign},{image:held},{image:blind}],{live:[live],holders:{[held+".m"]:3,[blind+".m"]:null}});
 const rows=await sweepOrphanImagesV1(root,a.ports,{dryRun:false});
 expect(rows.map(row=>`${row.image.split("/").slice(-2,-1)[0]}:${row.result}:${row.reason}`)).toEqual(["r:detached:polite","g:kept:held","n:kept:holders-unknown"]);
 expect(a.calls).toEqual(["polite /dev/disk10"]);
 const b=world([{image:gone}],{polite:false});
 expect((await sweepOrphanImagesV1(root,b.ports,{dryRun:false})).map(row=>row.result)).toEqual(["forced"]);expect(b.calls).toEqual(["polite /dev/disk10","force /dev/disk10"]);
 const c=world([{image:gone}],{polite:false,holdersAfter:2});
 expect((await sweepOrphanImagesV1(root,c.ports,{dryRun:false})).map(row=>`${row.result}:${row.reason}`)).toEqual(["kept:held"]);expect(c.calls).toEqual(["polite /dev/disk10"]);
 const d=world([{image:gone}],{polite:false,force:false});
 expect((await sweepOrphanImagesV1(root,d.ports,{dryRun:false})).map(row=>row.result)).toEqual(["failed"]);
});

test("a dry run detaches nothing, the limit keeps the rest, an unreadable table answers nothing",async()=>{
 const root="/w",table=Array.from({length:P.maximumImages+2},(_,index)=>({image:`${root}/.cache/b/x${index}/fixed.dmg`}));
 const dry=world(table);expect((await sweepOrphanImagesV1(root,dry.ports,{dryRun:true})).filter(row=>row.reason==="dry-run")).toHaveLength(P.maximumImages);expect(dry.calls).toEqual([]);
 const real=world(table);const rows=await sweepOrphanImagesV1(root,real.ports,{dryRun:false});expect(rows.filter(row=>row.result==="detached")).toHaveLength(P.maximumImages);expect(rows.filter(row=>row.reason==="limit")).toHaveLength(2);
 expect(await sweepOrphanImagesV1(root,{...real.ports,attached:async()=>null},{dryRun:false})).toEqual([]);
});

const darwin=process.platform==="darwin"?test:test.skip;
darwin("hdiutil itself: an image whose file was deleted while attached is detached by the sweep and gone from the attach table",async()=>{
 const root=mkdtempSync(join(tmpdir(),"orphan-img-")),dir=join(root,".cache","b","z");mkdirSync(dir,{recursive:true});
 const image=join(dir,"fixed.dmg"),make=Bun.spawnSync(["hdiutil","create","-size","8m","-fs","HFS+","-volname","orphan","-ov",image]);
 try{
  if(make.exitCode!==0)return;
  const attach=Bun.spawnSync(["hdiutil","attach","-nobrowse","-mountpoint",join(dir,"m"),image].filter(Boolean) as string[]);
  if(attach.exitCode!==0)return;
  rmSync(image,{force:true});
  const ports=realOrphanImagePortsV1(),rows=await sweepOrphanImagesV1(root,ports,{dryRun:false});
  expect(rows.map(row=>row.result)).toEqual(["detached"]);
  const table=await ports.attached();expect((table??[]).some(row=>row.image.startsWith(root))).toBe(false);
 }finally{
  const info=Bun.spawnSync(["hdiutil","info"]).stdout.toString();const hit=info.split("====").find(block=>block.includes(root));const device=/(\/dev\/disk\d+)/.exec(hit??"")?.[1];
  if(device)Bun.spawnSync(["hdiutil","detach","-force",device]);
  rmSync(root,{recursive:true,force:true});
 }
},120000);
