import type {OwnerRecordStoreV1,OwnerViewV1,OwnerRecordV1} from "../🟨️.mjs";
import type {EnvironmentIndexV1} from "../../🧩️environment-components/🟨️.mjs";
import type {FleetExchangeV1} from "../🛰️fleet-exchange/🟨️.mjs";
/** 📋️ The owner table of the environment of a manifest. */
export declare function ownerTableOfManifestV1(manifest:{readonly owners:Readonly<Record<string,{readonly kind:string;readonly root:string;readonly nativeRoot?:string;readonly tag?:string}>>}):[string,string,string|null][];
/** 📌️ The environment pinned from a sealed manifest, or undefined when its parts do not digest to its environment. */
export declare function pinOfManifestV1(manifest:any):Readonly<{environment:string;index:EnvironmentIndexV1;facts?:undefined}>|undefined;
/** 🧱️ The manifest row of an owner of a view. */
export declare function viewRowV1(input:{fragment:{root:string;kind:string;targets:unknown;config?:string;nativeRoot?:string};record:OwnerRecordV1;bytes:number}):Readonly<Record<string,unknown>>;
/** 🪞️ The manifest of a view. */
export declare function composeViewManifestV1(input:{base:{pointer:any;manifest:any};view:OwnerViewV1;rows:ReadonlyMap<string,unknown>;parts?:{readonly sealed:boolean;readonly global?:string;readonly facts?:string;readonly frontier:string|null;readonly membership:string|null}}):Readonly<{pointer:any;manifest:any}>;
/** 🪞️ Serves current reads from published owner records. */
export declare function withOwnerViewV1<E extends object>(engine:E,deps:{fleet?:FleetExchangeV1;records:OwnerRecordStoreV1;parts:import("../🌐️part-records/🟨️.mjs").PartRecordStoreV1;implementation?:string;assemble?:(heads:ReadonlyMap<string,readonly OwnerRecordV1[]>,index:EnvironmentIndexV1,names:readonly string[],facts?:(name:string)=>string|undefined)=>OwnerViewV1;pins?:{pin(options?:{signal?:AbortSignal}):Promise<{readonly environment:string;readonly index:EnvironmentIndexV1;readonly facts:(name:string)=>string|undefined;readonly base:number;readonly identity:string}|undefined>};say?:(key:"usable",fields:Readonly<Record<string,string|number>>)=>void;fragmentSize?:(digest:string)=>number|undefined|Promise<number|undefined>}):E;
/** 💬️ The words of the view coverage. */
export declare function renderViewCoverageV1(fields:Readonly<Record<string,string|number>>,language:"en"|"de"):string;
