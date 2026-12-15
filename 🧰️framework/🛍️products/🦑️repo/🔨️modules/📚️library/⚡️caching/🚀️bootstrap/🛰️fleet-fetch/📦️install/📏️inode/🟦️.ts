/** 🧮️ Counts distinct authenticated index directories and symlink paths, a lower bound rather than the archive's complete inode demand. */
export function fleetInstallInodeLowerBoundV1(directories:readonly string[],links:readonly string[],windows:boolean):number{
 const normalize=windows?(path:string)=>path.toLowerCase():(path:string)=>path;return new Set([...directories,...links].map(normalize)).size;
}

/** 🧮️ Counts distinct planned paths and every implied parent; hardlink paths deliberately count separately. */
export function fleetInstallPlannedInodeUpperBoundV1(paths:Iterable<string>,check:()=>void=()=>undefined):number{
 const names=new Set<string>();let visited=0;
 for(const path of paths){if(visited++%1024===0)check();let current=path;while(current!==""){names.add(current);const at=current.lastIndexOf("/");if(at<0)break;current=current.slice(0,at);}}
 check();return names.size;
}

/** 🛂️ Refuses only a measured free-inode count below the proven lower bound. */
export function fleetInstallInodeRefusalV1(free:number|null,required:number):boolean{return free!==null&&free<required;}

/** 🚫️ Names a measured install restore resource refusal, which must not fall through to a local install. */
export class FleetInstallInodeRefusalV1 extends Error{
 readonly code="FLEET_INSTALL_INODES_INSUFFICIENT";
 readonly path: string;
 readonly available: number;
 readonly required: number;
 constructor(path:string,available:number,required:number){super(`Fleet install inode admission refused for ${path}: ${available} free, at least ${required} needed / Fleet-Installation wegen Inodes verweigert für ${path}: ${available} frei, mindestens ${required} benötigt`); this.path=path;this.available=available;this.required=required;this.name="FleetInstallInodeRefusalV1";}
}

/** 🚫️ Refuses an authenticated inode claim that cannot safely fund a restore or local fallback. */
export class FleetInstallInodeProofRefusalV1 extends Error{
 readonly code="FLEET_INSTALL_INODE_PROOF_INVALID";
 constructor(){super("Fleet install inode bound is inconsistent / Inode-Grenze der Fleet-Installation ist widersprüchlich");this.name="FleetInstallInodeProofRefusalV1";}
}

/** 🔎️ Identifies the restore admission refusal across the installer boundary. */
export const isFleetInstallInodeRefusalV1=(error:unknown):error is FleetInstallInodeRefusalV1|FleetInstallInodeProofRefusalV1=>error instanceof FleetInstallInodeRefusalV1||error instanceof FleetInstallInodeProofRefusalV1;
