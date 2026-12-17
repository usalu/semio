import {expect,test} from "bun:test";
import {runToolSyncV1} from "../../../../🧰️tools/🏃️run/🟦️.ts";
import {OVERLAY_BACKING_KINDS_V1,verifyOverlayBackingV1,type OverlayBackingSampleV1} from "../🔎️backing/🟦️.ts";
import vectors from "./backing-vectors.json" with {type:"json"};

const sample=():OverlayBackingSampleV1=>({image:{path:"/home/.lv.sparseimage",device:"1",inode:"10",links:"1",regular:true,symlink:false},mount:{path:"/home/.lv",device:"22",inode:"2",directory:true,symlink:false,marked:true,node:"/dev/disk21s1",nodeDevice:"22",nodeBlock:true},homeDevice:"1",rows:[{image:"/home/.lv.sparseimage",devices:["/dev/disk20","/dev/disk21"],mounts:["/home/.lv"]}]});

test("overlay backing verdict matches the independent Python vector",()=>{
 expect(OVERLAY_BACKING_KINDS_V1).toEqual(["verified","image","mount","mapping","changed","unreadable"]);
 const observations=vectors.map(row=>{const before=sample(),after=structuredClone(before) as any;
  if(row.mutate==="reordered"){after.image=Object.fromEntries(Object.entries(after.image).reverse());after.mount=Object.fromEntries(Object.entries(after.mount).reverse());}
  if(row.mutate==="missing")after.rows=[];
  if(row.mutate==="unrelated"){const other={image:"/other",devices:["/dev/disk30"],mounts:["/other-mount"]};(before.rows as any).push(other);after.rows.push(other);}
  if(row.mutate==="competing-mount")after.rows.push({image:"/other",devices:["/dev/disk30"],mounts:[after.mount.path]});
  if(row.mutate==="duplicate-image")after.rows.push({image:after.image.path,devices:["/dev/disk31"],mounts:["/other"]});
  if(row.mutate==="competing-device")after.rows.push({image:"/other",devices:["/dev/disk21"],mounts:["/other"]});
  if(row.mutate==="missing-device")after.rows[0].devices=[];
  if(row.mutate==="wrong-node")after.mount.node="/dev/disk30s1";
  if(row.mutate==="wrong-rdev")after.mount.nodeDevice="23";
  if(row.mutate==="changed-listing")after.rows[0].devices=["/dev/disk20","/dev/disk21","/dev/disk22"];
  if(row.mutate==="changed-image")after.image.inode="11";
  if(row.mutate==="changed-mount"){after.mount.device="23";after.mount.nodeDevice="23";}
  if(row.mutate==="same-device")after.mount.device=after.homeDevice;
  if(row.mutate==="image-symlink")after.image.symlink=true;
  if(row.mutate==="image-hardlink")after.image.links="2";
  if(row.mutate==="mount-symlink")after.mount.symlink=true;
  if(row.mutate==="markers")after.mount.marked=false;
  return {before,after};
 });
 const oracle=runToolSyncV1("python",["-I",import.meta.dir+"/backing-oracle.py",JSON.stringify(observations)],{encoding:"utf8",caller:import.meta.url,timeout:10000});
 expect(oracle.status).toBe(0);const expected=JSON.parse(oracle.stdout.toString()) as string[],actual=observations.map(row=>verifyOverlayBackingV1(row.before,row.after).kind);
 expect(actual).toEqual(expected);expect(actual).toEqual(vectors.map(row=>row.expected));
});

