/** 🏚️ Tests for the recovery of an image attached at a foreign mount point. */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{join}from"node:path";
import{testPythonV1}from"../../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import texts from"../../../../../../📖️texts/🔣️.json"with{type:"json"};
import{nativeImageInformationV1}from"../../📥️information/🟦️.ts";
import fixture from"./🔣️.json"with{type:"json"};
import{nativeImageStrandedMountV1,nativeImageStrandedVolumesV1,recoverNativeImageStrandedV1}from"../🟦️.ts";
const oracle=()=>{
 const python=testPythonV1();
 if(python===null)throw Error("Python required by the stranded oracle");
 const result=spawnSync(python,["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 if(result.status!==0)throw result.error??Error(result.stderr);
 return JSON.parse(result.stdout) as unknown[];
};
test("the decision equals the fixture and the independent plist oracle on every case",()=>{
 const ours=fixture.cases.map(row=>nativeImageStrandedMountV1(nativeImageInformationV1(row.plist),fixture.image,fixture.root)??null);
 expect(ours).toEqual(fixture.cases.map(row=>row.expected));
 expect(oracle()).toEqual(ours);
});
test("recovery detaches exactly the stranded whole disk once and leaves canonical, absent and foreign images alone",async()=>{
 for(const row of fixture.cases){
  const detached:string[]=[],stranded=await recoverNativeImageStrandedV1({sleep,inventory:async()=>nativeImageInformationV1(row.plist),detach:async device=>{detached.push(device);}},fixture.image,fixture.root);
  expect(detached,row.name).toEqual(row.expected===null?[]:[row.expected.device]);
  expect(stranded??null,row.name).toEqual(row.expected);
 }
});
test("a busy device refuses in both languages naming the image, the mount, the device and the canonical mount point",async()=>{
 const row=fixture.cases[0]!,cause=Error("hdiutil: couldn't unmount - Resource busy");
 const error=await recoverNativeImageStrandedV1({sleep,inventory:async()=>nativeImageInformationV1(row.plist),detach:async()=>{throw cause;}},fixture.image,fixture.root).catch(failure=>failure);
 expect(error.cause).toBe(cause);
 expect(error.key).toBe("process.nativeBuild.image-stranded");
 expect(error.values).toEqual({image:fixture.image,device:"/dev/disk4",mountPoints:row.expected!.mountPoints.join(", "),canonical:fixture.root});
 const entry=texts.messages["nativeBuild.image-stranded"];
 for(const text of[entry.en,entry.de])for(const name of["image","device","mountPoints","canonical"])expect(text).toContain("{"+name+"}");
});

const sleep=async()=>{};
const wedged=()=>{
 const information=nativeImageInformationV1(fixture.cases[2]!.plist.replace("<string>/dev/disk5</string></dict>","<string>/dev/disk5</string></dict><dict><key>dev-entry</key><string>/dev/disk5s1</string></dict><dict><key>dev-entry</key><string>/dev/disk6</string></dict><dict><key>dev-entry</key><string>/dev/disk6s1</string></dict>"));
 return {information,inventory:async()=>information};
};
test("an image attached with devices but without any kernel mount is remounted at its canonical mount point and not detached",async()=>{
 const{information,inventory}=wedged(),mounted:string[][]=[],detached:string[]=[];
 const image=fixture.image;
 expect(nativeImageStrandedVolumesV1(information,"/w/other.dmg")).toEqual([]);
 expect(nativeImageStrandedVolumesV1(information,image)).toEqual(["/dev/disk6s1","/dev/disk5s1"]);
 const result=await recoverNativeImageStrandedV1({sleep,inventory,detach:async device=>{detached.push(device);},remount:async(volume,root)=>{mounted.push([volume,root]);return volume==="/dev/disk6s1";}},image,fixture.root);
 expect(mounted).toEqual([["/dev/disk6s1",fixture.root]]);
 expect(detached).toEqual([]);
 expect(result).toEqual({device:"/dev/disk5",mountPoints:[],remounted:true});
});
test("a remount the kernel did not take falls back to the polite detach and a busy detach refuses with the unmounted-image text in both languages",async()=>{
 const{inventory}=wedged(),image=fixture.image,tried:string[]=[],cause=Error("hdiutil: couldn't unmount - Resource busy");
 const error=await recoverNativeImageStrandedV1({sleep,inventory,detach:async()=>{throw cause;},remount:async volume=>{tried.push(volume);return false;}},image,fixture.root).catch(failure=>failure);
 expect(tried.slice(0,2)).toEqual(["/dev/disk6s1","/dev/disk5s1"]);expect(tried.length).toBe(48);
 expect(error.key).toBe("process.nativeBuild.image-unmounted");
 expect(error.cause).toBe(cause);
 const entry=texts.messages["nativeBuild.image-unmounted"];
 for(const text of[entry.en,entry.de])for(const name of["image","device","canonical"])expect(text).toContain("{"+name+"}");
 const detached:string[]=[];
 expect(await recoverNativeImageStrandedV1({sleep,inventory,detach:async device=>{detached.push(device);},remount:async()=>{throw Error("diskutil failed");}},image,fixture.root)).toEqual({device:"/dev/disk5",mountPoints:[]});
 expect(detached).toEqual(["/dev/disk5"]);
});
test("an image attached at a foreign mount is detached and never remounted",async()=>{
 const row=fixture.cases[0]!,remounts:string[]=[],detached:string[]=[];
 await recoverNativeImageStrandedV1({sleep,inventory:async()=>nativeImageInformationV1(row.plist),detach:async device=>{detached.push(device);},remount:async volume=>{remounts.push(volume);return true;}},fixture.image,fixture.root);
 expect(remounts).toEqual([]);
 expect(detached).toEqual([row.expected!.device]);
});

const mountedAtRoot=()=>nativeImageInformationV1(fixture.cases.find(row=>row.expected===null&&row.plist.includes(fixture.root)&&row.plist.includes(fixture.image))?.plist??fixture.cases.find(row=>row.expected===null)!.plist);
test("a busy device is a deferred release: it waits the back-off, reads the inventory again and ends when the holder finished its attach",async()=>{
 const row=fixture.cases[0]!,waits:number[]=[],cause=Error("/usr/bin/hdiutil detach /dev/disk4 exited with status 16 signal null"),reads=[nativeImageInformationV1(row.plist),nativeImageInformationV1(row.plist),mountedAtRoot()];
 let detaches=0;
 const result=await recoverNativeImageStrandedV1({inventory:async()=>reads.shift()!,detach:async()=>{detaches++;throw cause;},sleep:async milliseconds=>{waits.push(milliseconds);}},fixture.image,fixture.root);
 expect(result).toBeUndefined();
 expect(detaches).toBe(2);
 expect(waits).toEqual([500,1000]);
});
test("a busy device that frees up is detached on a later attempt without any failure",async()=>{
 const row=fixture.cases[0]!,waits:number[]=[],cause=Error("hdiutil: couldn't unmount \"disk15\" - Resource busy");
 let detaches=0;
 const result=await recoverNativeImageStrandedV1({inventory:async()=>nativeImageInformationV1(row.plist),detach:async()=>{if(++detaches<4)throw cause;},sleep:async milliseconds=>{waits.push(milliseconds);}},fixture.image,fixture.root);
 expect(result).toEqual(row.expected);
 expect(waits).toEqual([500,1000,2000]);
});
test("a device that stays busy through every attempt refuses once and any other failure refuses at once",async()=>{
 const row=fixture.cases[0]!,waits:number[]=[];
 let detaches=0;
 const busy=await recoverNativeImageStrandedV1({inventory:async()=>nativeImageInformationV1(row.plist),detach:async()=>{detaches++;throw Error("hdiutil detach /dev/disk4 exited with status 16 signal null");},sleep:async milliseconds=>{waits.push(milliseconds);}},fixture.image,fixture.root).catch(failure=>failure);
 expect(busy.key).toBe("process.nativeBuild.image-stranded");
 expect(detaches).toBe(24);
 expect(waits.length).toBe(23);
 let other=0;
 const refused=await recoverNativeImageStrandedV1({inventory:async()=>nativeImageInformationV1(row.plist),detach:async()=>{other++;throw Error("hdiutil detach /dev/disk4 exited with status 1 signal null");},sleep},fixture.image,fixture.root).catch(failure=>failure);
 expect(refused.key).toBe("process.nativeBuild.image-stranded");
 expect(other).toBe(1);
});

import topology from "./topology.json" with {type:"json"};
import {nativeImageUnmountedTopologyV1} from "../🟦️.ts";
test("unmounted topology agrees with neutral fixture and Python oracle",()=>{const ours=topology.cases.map(row=>nativeImageUnmountedTopologyV1(row.information,row.apfs,topology.image,row.mountTable)??null);expect(ours).toEqual(topology.cases.map(row=>row.expected));const python=testPythonV1();if(python===null)throw Error("Python required");const run=spawnSync(python,["-I",join(import.meta.dir,"topology.py"),join(import.meta.dir,"topology.json")],{encoding:"utf8"});expect(run.status).toBe(0);expect(JSON.parse(run.stdout)).toEqual(ours);});
