import type {ResourceLeaseControl} from "../../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import type {HostCommitmentHolderV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🧮️commitment/🚧️refusal.ts";

/** 🔌️ What the judgement of a compiler image leftover observes and does: the kind of the path, its entries, whether an image is mounted in it, whether its image custody is published, whether a live lease holds its image resources, whether its recorded geometry is the declared one, whether it is attached (an unmounted image is attached at its image root) and whether it passes a read-only filesystem check, the detach of a mounted image, and the removal of an empty directory or the quarantine of a populated one (which refuses while a lane lock or an open file uses it); `holders`, `pause` and `now` are given only where a held leftover is waited for: who holds it, a cancellable pause and the clock. */
export type DeadBirthPortsV1=Readonly<{kind:(directory:string)=>"absent"|"directory"|"other";entries:(directory:string)=>number;mounted:(directory:string)=>boolean;published:(leaseDirectory:string,directory:string)=>boolean;held:(leaseDirectory:string,directory:string,control:ResourceLeaseControl)=>Promise<boolean>;geometry:(directory:string)=>boolean;attach:(directory:string,control:ResourceLeaseControl)=>Promise<boolean>;healthy:(directory:string,control:ResourceLeaseControl)=>Promise<boolean>;detach:(directory:string,control:ResourceLeaseControl)=>Promise<boolean>;remove:(directory:string)=>void;quarantine:(directory:string,control:ResourceLeaseControl)=>Promise<boolean>;holders?:(leaseDirectory:string,directory:string)=>readonly HostCommitmentHolderV1[];pause?:(milliseconds:number,control:ResourceLeaseControl)=>Promise<void>;now?:()=>number}>;

/** 🎐 The facts one leftover is judged by; `geometry`, `attachable` and `healthy` are observed only for an idle, published, committed image and are `true` otherwise. */
export type CompilerLeftoverFactsV1=Readonly<{kind:"absent"|"directory"|"other";entries:number;mounted:boolean;published:boolean;held:boolean;committed:boolean;geometry:boolean;attachable:boolean;healthy:boolean}>;

/** 🪬 What becomes of a leftover: `absent` and `empty` need nothing or a removal, `keep` is no directory, `held` is used by a live holder, `adopt` is a published idle image of the declared geometry that attaches and passes its check (the existing lane: reattach, lease again and continue), `retire` is everything else (detach if mounted, then quarantine). */
export type CompilerLeftoverVerdictV1="absent"|"keep"|"empty"|"held"|"adopt"|"retire";

/** 🫴 The one decision about a compiler image leftover: only a published, committed, idle image of the declared geometry that attaches and passes its filesystem check is adopted as the existing lane; a live holder keeps it as is; an unpublished, unfinished, differently sized or corrupt one is retired and born again. Pure.
 * @see ../🧪️tests/leftover-adoption.json
 * @see ../🧪️tests/leftover-adoption-oracle.py */
export function decideCompilerLeftoverV1(facts:CompilerLeftoverFactsV1):CompilerLeftoverVerdictV1{
 if(facts.kind==="absent")return "absent";
 if(facts.kind==="other")return "keep";
 if(facts.entries===0)return "empty";
 if((facts.mounted||facts.published)&&facts.held)return "held";
 return facts.published&&facts.committed&&facts.geometry&&facts.attachable&&facts.healthy?"adopt":"retire";
}

/** 🫶 Observes the facts of a leftover through the ports in order of cost and stops observing as soon as the verdict is fixed: holders only of a mounted or published image, geometry, attach and filesystem check only of an idle published committed image, each only when the one before held. */
export async function observeCompilerLeftoverV1(directory:string,leaseDirectory:string,control:ResourceLeaseControl,committed:(directory:string)=>boolean,ports:DeadBirthPortsV1):Promise<CompilerLeftoverFactsV1>{
 const kind=ports.kind(directory);
 const base={kind,entries:0,mounted:false,published:false,held:false,committed:false,geometry:true,attachable:true,healthy:true} as const;
 if(kind!=="directory")return base;
 const entries=ports.entries(directory);
 if(entries===0)return {...base,entries};
 const mounted=ports.mounted(directory),published=ports.published(leaseDirectory,directory);
 const held=mounted||published?await ports.held(leaseDirectory,directory,control):false;
 const facts={...base,entries,mounted,published,held,committed:committed(directory)};
 if(held||!facts.published||!facts.committed)return facts;
 const geometry=ports.geometry(directory);
 if(!geometry)return {...facts,geometry};
 const attachable=mounted||await ports.attach(directory,control);
 if(!attachable)return {...facts,attachable};
 return {...facts,healthy:await ports.healthy(directory,control)};
}
