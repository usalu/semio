import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import ts from "typescript";
import cases from "./🔣️.json" with { type: "json" };
import { admitDarwinHostContainerObservationV1, requireSameDarwinHostContainerObservationV1 } from "../🟦️.ts";
import { nativeImageInformationV1 } from "../../../🍎️image/📥️information/🟦️.ts";

test("Darwin container identity requires one exact host volume and no mounted image", () => {
 const db = new Database(":memory:");
 try { for (const row of cases) {
  const volume = { DeviceIdentifier: "disk3s1", APFSVolumeUUID: "11111111-2222-3333-4444-555555555555" };
  const info = { DeviceIdentifier: volume.DeviceIdentifier, VolumeUUID: volume.APFSVolumeUUID, APFSContainerReference: "disk3" };
  const container = { ContainerReference: "disk3", APFSContainerUUID: row.uuid, Volumes: Array(row.members).fill(volume) };
  const inventory = { images: row.image ? [{ "system-entities": [{ "dev-entry": "/dev/disk3" }] }] : [] };
  let accepted = false;
  try { const result = admitDarwinHostContainerObservationV1(info, { Containers: Array(row.containers).fill(container) }, inventory); requireSameDarwinHostContainerObservationV1(result, row.change ? { ...result, volumeUuid: "AAAAAAAA-BBBB-CCCC-DDDD-EEEEEEEEEEEE" } : result); accepted = result.containerUuid === row.uuid; } catch {}
  const oracle = db.query("select ?1 = 1 and ?2 = 1 and ?3 != '' and ?3 != '00000000-0000-0000-0000-000000000000' and not ?4 and not ?5 as accepted").get(row.containers, row.members, row.uuid, Number(row.image), Number(row.change)) as { accepted: number };
  expect(accepted, row.id).toBe(row.accepted);
  expect(accepted, row.id).toBe(Boolean(oracle.accepted));
 } } finally { db.close(); }
});

test("owned query repeats the same physical volume observation", async () => {
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("identity.ts",source,ts.ScriptTarget.Latest,true),names=new Set(["dfDevice","readDarwinHostContainerObservationV1"]),nodes=tree.statements.filter((n):n is ts.FunctionDeclaration=>ts.isFunctionDeclaration(n)&&!!n.name&&names.has(n.name.text));expect(nodes).toHaveLength(2);
 const code=ts.transpileModule(nodes.map(node=>node.getText(tree).replace(/^export /u,"")).join("\n")+";return readDarwinHostContainerObservationV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 for(const changed of [false,true]){
  const control={signal:new AbortController().signal},events:string[]=[],volume="11111111-2222-3333-4444-555555555555",container="A1B2C3D4-1111-2222-3333-444455556666";let calls=0;
  const ports={process:{platform:"darwin"},isAbsolute:(s:string)=>s.startsWith("/"),checkResourceLeaseControl:()=>{},withRequestedIssuedResourceControlV1:(control:unknown,_ms:number,body:Function)=>body(control),realpathSync:(s:string)=>s,lstatSync:()=>({isDirectory:()=>true,isSymbolicLink:()=>false,dev:1n,ino:2n}),nativeImageBoundedRunnerV1:(run:Function)=>run,captureOwnedCommandV1:async(program:string,args:string[])=>{events.push([program,...args].join(" "));if(program==="/bin/df"){calls++;return "Filesystem 512-blocks Used Available Capacity Mounted on\n/dev/disk3s1 100 20 80 20% /System/Volumes/Data\n";}if(program==="/usr/bin/hdiutil")return JSON.stringify({images:[]});if(args[0]==="info")return JSON.stringify({DeviceIdentifier:"disk3s1",VolumeUUID:volume,APFSContainerReference:"disk3"});return JSON.stringify({Containers:[{ContainerReference:"disk3",APFSContainerUUID:changed&&calls===2?"AAAAAAAA-BBBB-CCCC-DDDD-EEEEEEEEEEEE":container,Volumes:[{DeviceIdentifier:"disk3s1",APFSVolumeUUID:volume}]}]});},protocol:{commandMilliseconds:10000,maximumOutputBytes:1048576,maximumOutputLines:16384},nativeImageInformationV1:JSON.parse,admitDarwinHostContainerObservationV1,requireSameDarwinHostContainerObservationV1,device:(x:string)=>x};
  const run=new Function(...Object.keys(ports),code)(...Object.values(ports));let value:string|undefined;try{value=(await run("/host",control)).containerUuid}catch{}expect(value).toBe(changed?undefined:container);expect(events).toHaveLength(8);
 }
});

test("sibling APFS volumes share the same durable container identity", () => {
 const volumes=[{DeviceIdentifier:"disk3s1",APFSVolumeUUID:"11111111-2222-3333-4444-555555555555"},{DeviceIdentifier:"disk3s2",APFSVolumeUUID:"AAAAAAAA-BBBB-CCCC-DDDD-EEEEEEEEEEEE"}],inventory={Containers:[{ContainerReference:"disk3",APFSContainerUUID:"A1B2C3D4-1111-2222-3333-444455556666",Volumes:volumes}]};
 const observed=volumes.map(volume=>admitDarwinHostContainerObservationV1({DeviceIdentifier:volume.DeviceIdentifier,VolumeUUID:volume.APFSVolumeUUID,APFSContainerReference:"disk3"},inventory,{images:[]}));
 expect(observed[0]!.containerUuid).toBe(observed[1]!.containerUuid);expect(observed[0]!.volumeUuid).not.toBe(observed[1]!.volumeUuid);
});

test("the native plist parser admits the independently validated host fixture", () => {
 const fixture=nativeImageInformationV1(readFileSync(new URL("./🗂️host.plist",import.meta.url),"utf8"));
 expect(admitDarwinHostContainerObservationV1(fixture.info,fixture.list,fixture.images).containerUuid).toBe("A1B2C3D4-1111-2222-3333-444455556666");
});

test("an attaching image entity without a device entry is no host container", () => {
 const volume = { DeviceIdentifier: "disk3s1", APFSVolumeUUID: "11111111-2222-3333-4444-555555555555" };
 const info = { DeviceIdentifier: volume.DeviceIdentifier, VolumeUUID: volume.APFSVolumeUUID, APFSContainerReference: "disk3" };
 const inventory = { Containers: [{ ContainerReference: "disk3", APFSContainerUUID: "99999999-2222-3333-4444-555555555555", Volumes: [volume] }] };
 expect(admitDarwinHostContainerObservationV1(info, inventory, { images: [{ "system-entities": [{ "content-hint": "GUID_partition_scheme" }, { "dev-entry": "/dev/disk40" }] }] }).containerReference).toBe("disk3");
 expect(() => admitDarwinHostContainerObservationV1(info, inventory, { images: [{ "system-entities": [{ "dev-entry": 7 }] }] })).toThrow("Exact mounted image inventory required");
 expect(() => admitDarwinHostContainerObservationV1(info, inventory, { images: [{ "system-entities": [{}, { "dev-entry": "/dev/disk3" }] }] })).toThrow("Host allocation container cannot be a mounted disk image");
});
