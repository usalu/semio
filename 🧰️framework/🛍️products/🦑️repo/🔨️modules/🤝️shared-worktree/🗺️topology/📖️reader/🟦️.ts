import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from ".././🧬️schema/🔣️.json" with {type:"json"};
import topologyJson from ".././🔣️.json" with {type:"json"};
import buildPolicy from "../../../📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import type {SidecarSettingsV1} from "../../🔁️replica/🧷️sidecars/🟦️.ts";

/** 🖥️ The operating systems of the fleet; the canonical worktree and store mount are fixed per one of them. */
export type FleetPlatformV1="linux"|"macos"|"windows";

type ByPlatform=Readonly<Record<FleetPlatformV1,string>>;

/** 🖥️ The group server: its operating system, the protocol of its share, the network of its workers and, on Windows, the local folder of the share, shaped by `🧬️schema/🔣️.json`. */
export type FleetServerV1=Readonly<{platform:FleetPlatformV1;protocol:"nfs"|"smb";network?:string;machines?:readonly string[];directory?:string}>;

/** 🚪️ The ports of the services of a group server (cache, scheduler gRPC, scheduler worker API), shaped by `🧬️schema/🔣️.json` (`Ports`). */
export type FleetPortsV1=Readonly<{cache:number;scheduler:number;worker:number}>;

/** 🔗️ How a group reaches one peer group, shaped by `🧬️schema/🔣️.json` (`Link`): `direct` (authenticated HTTP to routable endpoints) or `relayed` (store-and-forward through the mounted stores). */
export type FleetLinkV1=Readonly<{transport:"direct"|"relayed";endpoints?:readonly string[];serverKey?:string}>;

/** 🎭️ The origin that fulfils each role of a group (store, cache, scheduler, relay), shaped by `🧬️schema/🔣️.json` (`Roles`). */
export type FleetRolesV1=Readonly<{store:string;cache:string;scheduler:string;relay:string}>;

/** 👥️ One group of machines with the origins that fulfil its roles, its NFS export, its cache instance and the read-only mounts of the other groups, shaped by `🧬️schema/🔣️.json`. `nfs.host` and `cache.endpoint` are never committed: they are the addresses of the store and cache roles that `bindFleetHostsV1` resolves into a topology for one rendering. */
export type FleetGroupV1=Readonly<{id:string;ports?:FleetPortsV1;access?:Readonly<{enforceNetwork:boolean;transport?:Readonly<{crossGroup?:"sealed";inGroup?:"sealed"|"trusted-lan"}>}>;links?:Readonly<Record<string,FleetLinkV1>>;roles:FleetRolesV1;nfs:Readonly<{host?:string;export:string}>;server:FleetServerV1;cache:Readonly<{instance:string;endpoint?:string}>;peers:Readonly<Record<string,string>>}>;

/** 🗺️ The committed fleet topology, shaped by `🧬️schema/🔣️.json`. */
export type FleetTopologyV1=Readonly<{version:1;worktree:ByPlatform;storeMount:ByPlatform;groups:readonly FleetGroupV1[];replica:Readonly<{pollMilliseconds:number;scanSeconds:number;debounceMilliseconds:number;retentionDays:number;bootstrapMinutes:number;reload:Readonly<{quietSeconds:number;minimumIntervalSeconds:number;maximumDeferSeconds:number;jitterSeconds:number;fullWalkAfterGapSeconds:number}>;compaction:Readonly<{automatic:boolean;snapshotEvents:number;safetyHours:number;staleHours:number;catchUpEvents:number}>}>;sidecars?:SidecarSettingsV1}>;

/** 📖️ Reads the committed topology (or the given value) and refuses any drift from its schema, duplicate group ids, peer sets that are not exactly the other groups and server settings that cannot work (smb off Windows, a Windows server without a folder or share name, a macOS server that exports outside /Users and /Volumes, a macOS server next to an smb group). */
export function readTopologyV1(value:unknown=topologyJson):FleetTopologyV1{
 const errors=validateJsonSchemaSubset({$ref:"#/definitions/Topology"},value,schema);
 if(errors.length)throw Error(`Closed fleet topology required: ${errors[0]}`);
 const topology=value as FleetTopologyV1,ids=topology.groups.map(group=>group.id);
 if(new Set(ids).size!==ids.length)throw Error("Closed fleet topology required: group ids must be unique");
 for(const group of topology.groups){
  const expected=ids.filter(id=>id!==group.id).sort().join(),actual=Object.keys(group.peers).sort().join();
  if(expected!==actual)throw Error(`Closed fleet topology required: ${group.id} must mount exactly the peers ${expected}`);
  for(const linked of Object.keys(group.links??{}))if(!Object.hasOwn(group.peers,linked))throw Error(`Closed fleet topology required: ${group.id} links ${linked}, which it does not mount as a peer`);
  for(const [linked,link] of Object.entries(group.links??{}))if(link.transport==="relayed"&&(link.endpoints?.length??0)>0)throw Error(`Closed fleet topology required: ${group.id} lists endpoints for the relayed link to ${linked}`);
  const {server}=group,refuse=(reason:string):never=>{throw Error(`Closed fleet topology required: ${group.id} ${reason}`);};
  if(group.cache.instance!==buildPolicy.remoteCache.defaults.instance)refuse(`needs cache.instance to be the policy instance ${buildPolicy.remoteCache.defaults.instance}, the one namespace every reader of the fleet uses / braucht cache.instance gleich der Instanz der Richtlinie ${buildPolicy.remoteCache.defaults.instance}, dem einen Namensraum aller Leser der Flotte`);
  for(const [role,origin] of Object.entries(group.roles))if(!origin.startsWith(`${group.id}-`))refuse(`needs the ${role} role to name an origin of its own group (${group.id}-...), not ${origin}`);
  if(server.protocol==="smb"&&server.platform!=="windows")refuse("shares over smb, which only a windows server does");
  if(server.platform==="windows"){
   if(server.directory===undefined)refuse("needs server.directory, the local folder of the share, on a windows server");
   if(!/^\/[A-Za-z0-9._-]+$/u.test(group.nfs.export))refuse("needs a single-segment share name such as /semio-store as nfs.export on a windows server");
  }else if(server.directory!==undefined)refuse("takes server.directory only on a windows server");
  if(server.platform==="macos"&&!/^\/(Users|Volumes)\//u.test(group.nfs.export))refuse("needs an nfs.export below /Users or /Volumes on a macos server");
 }
 if(topology.groups.some(group=>group.server.protocol==="smb")&&topology.groups.some(group=>group.server.platform==="macos"))throw Error("Closed fleet topology required: a macos server cannot read the smb store of another group");
 return Object.freeze(topology);
}

/** 🔎️ Resolves one group by id and refuses an unknown one. */
export function groupV1(topology:FleetTopologyV1,groupId:string):FleetGroupV1{
 const group=topology.groups.find(candidate=>candidate.id===groupId);
 if(!group)throw Error(`Declared fleet group required: ${groupId} (known: ${topology.groups.map(candidate=>candidate.id).join(", ")})`);
 return group;
}

export const MACOS_PEER_DIRECTORY_V1="/Volumes/semio-peers";

/** 🏷️ The address of the store role of a bound group; an unbound group is refused with the way out. */
export function hostOf(nfs:FleetGroupV1["nfs"]):string{
 if(nfs.host===undefined)throw Error("Resolved address of the store role required: pass --address <origin>=<address>, set SEMIO_FLEET_GROUP and SEMIO_FLEET_STORE_ADDRESS, or let `repo fleet` resolve it from the published addresses / Aufgelöste Adresse der Speicher-Rolle erforderlich");
 return nfs.host;
}

/** 🤝️ The address of a peer group's store for the exports, firewall and mounts of a server plan: its resolved address, or the id of its store origin while that is unresolved (a name that resolves nowhere, which the provisioning leaves out with a warning, the way it leaves out any peer that does not answer). */
export const peerHostV1=(group:FleetGroupV1):string=>group.nfs.host??group.roles.store;

export const storeSourceV1=(platform:FleetPlatformV1,nfs:FleetGroupV1["nfs"]):string=>platform==="windows"?`\\\\${hostOf(nfs)}${nfs.export.replaceAll("/","\\")}`:`${hostOf(nfs)}:${nfs.export}`;
/** 📮️ Where a group server finds the store of a peer group, mounted read-only on the platform of that server: the `peers` path on Linux, `/Volumes/semio-peers/<id>` on macOS, the UNC path of the share on Windows. The relay, the read-through of the cache and the registry of fleet identities all read the peer through this one path. */
export function peerStorePathV1(topology:FleetTopologyV1,group:FleetGroupV1,peerId:string):string{
 const peer=groupV1(topology,peerId);
 return group.server.platform==="linux"?group.peers[peerId]!:group.server.platform==="macos"?`${MACOS_PEER_DIRECTORY_V1}/${peerId}`:storeSourceV1("windows",{...peer.nfs,host:peerHostV1(peer)});
}
