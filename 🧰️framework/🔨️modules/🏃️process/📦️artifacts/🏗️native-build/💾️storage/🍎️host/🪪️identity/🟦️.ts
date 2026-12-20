import { lstatSync, realpathSync } from "node:fs";
import { isAbsolute } from "node:path";
import { captureOwnedCommandV1 } from "../../../../../🎛️owned-execution/🟦️.ts";
import { checkResourceLeaseControl, type ResourceLeaseControl } from "../../../../../🔒️leases/🟦️.ts";
import { nativeImageInformationV1 } from "../../🍎️image/📥️information/🟦️.ts";
import { withRequestedIssuedResourceControlV1 } from "../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

const protocol = schema.$defs.Protocol.const;
const uuid = (value: unknown): string => {
 if (typeof value !== "string" || !/^[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}$/iu.test(value) || /^0{8}-(?:0{4}-){3}0{12}$/u.test(value)) throw Error("Canonical nonzero APFS UUID required");
 return value.toUpperCase();
};
const record = (value: unknown): Record<string, unknown> => {
 if (!value || typeof value !== "object" || Array.isArray(value)) throw Error("APFS inventory dictionary required");
 return value as Record<string, unknown>;
};
const rows = (value: unknown, maximum: number): unknown[] => {
 if (!Array.isArray(value) || value.length > maximum) throw Error("Bounded APFS inventory required");
 return value;
};
const device = (value: unknown, container = false): string => {
 if (typeof value !== "string" || !(container ? /^disk[0-9]+$/u : /^disk[0-9]+(?:s[0-9]+)+$/u).test(value)) throw Error("Canonical APFS device reference required");
 return value;
};
/** 🪪️ The durable allocation-container UUID and the transient proof of its mounted volume. */
export type DarwinHostContainerObservationV1 = Readonly<{ containerUuid: string; volumeUuid: string; containerReference: string; volumeDevice: string }>;
/** 🔎️ Admits one complete APFS container and volume association, excluding mounted disk images. */
export function admitDarwinHostContainerObservationV1(information: unknown, inventory: unknown, images: unknown): DarwinHostContainerObservationV1 {
 const info = record(information), reference = device(info.APFSContainerReference, true), volumeDevice = device(info.DeviceIdentifier), volumeUuid = uuid(info.VolumeUUID);
 const containers = rows(record(inventory).Containers, protocol.maximumContainers).map(record);
 if (containers.length !== 1 || containers[0]!.ContainerReference !== reference) throw Error("One exact APFS container required");
 const container = containers[0]!, containerUuid = uuid(container.APFSContainerUUID), volumes = rows(container.Volumes, protocol.maximumVolumes).map(record).map(row => ({ device: device(row.DeviceIdentifier), uuid: uuid(row.APFSVolumeUUID) }));
 if (new Set(volumes.map(row => row.device)).size !== volumes.length || new Set(volumes.map(row => row.uuid)).size !== volumes.length) throw Error("Unique APFS volume roster required");
 const matched = volumes.filter(row => row.device === volumeDevice || row.uuid === volumeUuid);
 if (matched.length !== 1 || matched[0]!.device !== volumeDevice || matched[0]!.uuid !== volumeUuid) throw Error("One exact APFS volume membership required");
 for (const image of rows(record(images).images, protocol.maximumVolumes)) {
  const entries = rows(record(image)["system-entities"], protocol.maximumVolumes);
  for (const entity of entries) {
   const entry = record(entity)["dev-entry"];
   if (entry === undefined) continue;
   if (typeof entry !== "string") throw Error("Exact mounted image inventory required");
   if (entry === "/dev/" + reference || entry === "/dev/" + volumeDevice) throw Error("Host allocation container cannot be a mounted disk image");
  }
 }
 return Object.freeze({ containerUuid, volumeUuid, containerReference: reference, volumeDevice });
}
/** 🔁️ Refuses a changed mount, membership or shared allocation container. */
export function requireSameDarwinHostContainerObservationV1(before: DarwinHostContainerObservationV1, after: DarwinHostContainerObservationV1): void {
 if (before.containerUuid !== after.containerUuid || before.volumeUuid !== after.volumeUuid || before.containerReference !== after.containerReference || before.volumeDevice !== after.volumeDevice) throw Error("Host APFS allocation container changed during observation");
}
function dfDevice(text: string): string {
 const lines = text.trimEnd().split("\n");
 if (lines.length !== 2 || !/^Filesystem\s/u.test(lines[0]!)) throw Error("One exact host filesystem report required");
 const match = /^\/dev\/(disk[0-9]+(?:s[0-9]+)+)\s+\d+\s+\d+\s+\d+\s+\d+%\s+\/.*$/u.exec(lines[1]!);
 if (!match) throw Error("Mounted APFS filesystem device required");
 return device(match[1]);
}
/** 🍎️ Reads the stable host APFS container and volume UUIDs through bounded owned commands. */
export async function readDarwinHostContainerObservationV1(directory: string, control: ResourceLeaseControl): Promise<DarwinHostContainerObservationV1> {
 if (process.platform !== "darwin" || !isAbsolute(directory)) throw Error("Absolute Darwin host directory required");
 checkResourceLeaseControl(control);
 const path = realpathSync(directory), original = lstatSync(path, { bigint: true });
 if (!original.isDirectory() || original.isSymbolicLink()) throw Error("Existing physical host directory required");
 const run=(program:string,args:readonly string[])=>withRequestedIssuedResourceControlV1(control,protocol.commandMilliseconds,actual=>
  captureOwnedCommandV1(program,args,path,{control:actual,signal:actual.signal,env:{PATH:"/usr/bin:/bin:/usr/sbin:/sbin",LANG:"C",LC_ALL:"C"},output:{maximumBytes:protocol.maximumOutputBytes,maximumLines:protocol.maximumOutputLines}}));
 const observe = async (): Promise<DarwinHostContainerObservationV1> => {
  checkResourceLeaseControl(control);
  const mounted = dfDevice(await run("/bin/df", ["-P", path])), info = nativeImageInformationV1(await run("/usr/sbin/diskutil", ["info", "-plist", mounted]));
  if (info.DeviceIdentifier !== mounted) throw Error("Original host filesystem device changed");
  const reference = device(info.APFSContainerReference, true), list = nativeImageInformationV1(await run("/usr/sbin/diskutil", ["apfs", "list", "-plist", reference])), images = nativeImageInformationV1(await run("/usr/bin/hdiutil", ["info", "-plist"]));
  return admitDarwinHostContainerObservationV1(info, list, images);
 };
 const before = await observe(), after = await observe(), current = lstatSync(path, { bigint: true });
 requireSameDarwinHostContainerObservationV1(before, after);
 if (realpathSync(directory) !== path || !current.isDirectory() || current.isSymbolicLink() || current.dev !== original.dev || current.ino !== original.ino) throw Error("Original host directory changed during container observation");
 checkResourceLeaseControl(control);return before;
}
/** 🪪️ Reads the UUID of the physical host's shared allocation container. */
export async function readDarwinHostContainerIdentityV1(directory: string, control: ResourceLeaseControl): Promise<string> { return (await readDarwinHostContainerObservationV1(directory, control)).containerUuid; }
