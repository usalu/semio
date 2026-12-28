/** 🧱️ Contract: the canary needs room on the host and inside the image, and a volume list that cannot be read is refused before anything is written. An independent Python computation decides the same room cases.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {requireTestToolV1} from "../../../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import {spawnSync} from "node:child_process";
import {existsSync} from "node:fs";
import {basename,join} from "node:path";
import rows from "./🧱️room.json";
import schema from "../🧬️schema/🔣️.json";
import {createNativeImageDarwinKickPortV1,nativeImageKickCanaryFitsV1} from "../🟦️.ts";

const {canaryBytes,canaryHostFreeMultiplier,canaryFile}=schema.definitions.Protocol.const;
const plist=(body:string)=>`<?xml version="1.0"?><plist version="1.0">${body}</plist>`;
const info=plist("<dict><key>APFSContainerReference</key><string>disk7</string><key>SolidState</key><true/></dict>");
const owner=plist("<dict><key>images</key><array><dict><key>image-path</key><string>/i</string><key>system-entities</key><array><dict><key>dev-entry</key><string>/dev/disk7</string></dict></array></dict></array></dict>");

test("the canary fits only with room on both sides, as an independent computation says",()=>{
 const oracle=spawnSync(requireTestToolV1("python"),["-I","-c",`import json,sys
need=${canaryBytes}*${canaryHostFreeMultiplier}
print(json.dumps([all(v is not None and v>=need for v in (r["host"],r["volume"])) for r in json.load(sys.stdin)]))`],{input:JSON.stringify(rows.room),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(rows.room.map(row=>row.fits));
 expect(rows.room.map(row=>nativeImageKickCanaryFitsV1(row.host??undefined,row.volume??undefined))).toEqual(rows.room.map(row=>row.fits));
});

test("a nearly full image gets no canary",async()=>{
 const list=plist("<dict><key>Containers</key><array><dict><key>Volumes</key><array><dict><key>DeviceIdentifier</key><string>disk7s2</string><key>Name</key><string>semio-trim</string></dict></array></dict></array></dict>");
 let scratch="",mounted=false;const asked:string[]=[];
 const port=createNativeImageDarwinKickPortV1({image:"/i",mountPoint:"/m",allocated:()=>5,mountedAt:()=>true,free:path=>{asked.push(path);return path===scratch?1048576:canaryBytes*canaryHostFreeMultiplier;},run:async(program,args)=>{
  if(args[0]==="mount"){scratch=args[args.indexOf("-mountPoint")+1]!;mounted=true;}
  if(args[0]==="unmount"){expect(existsSync(join(scratch,canaryFile))).toBe(false);mounted=false;}
  if(basename(program)==="mount")return mounted?`/dev/disk7s2 on ${scratch} (apfs, local)\n`:"";
  return basename(program)==="hdiutil"?owner:args[0]==="info"?info:args[1]==="list"?list:"";
 }});
 await port.ensure();await port.kick();
 expect(asked).toEqual(["/",scratch]);expect(port.canary?.()).toBeUndefined();
 await port.dispose();
});

for(const row of rows.lists)test(row.name,async()=>{
 const log:string[]=[];let reads=0;
 const port=createNativeImageDarwinKickPortV1({image:"/i",mountPoint:"/m",run:async(program,args)=>{log.push(args.join(" "));return basename(program)==="hdiutil"?owner:args[0]==="info"?info:args[1]==="list"?plist(row.lists[Math.min(reads++,row.lists.length-1)]!):"";}});
 await expect(port.ensure()).rejects.toThrow(row.error);
 expect(log.some(line=>line.includes("addVolume"))).toBe(row.added);
});
