import{ownProcessIdentityV1,processIdentityVerdictV1,readProcessStartV1,type ProcessIdentityV1,type ProcessStartReadV1}from"../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import{systemAncestryV1}from"../../../../../../../🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 📐️ The variables a pin is made of and the commands that never hand it on.
 * @see ./🧬️schema/🔣️.json */
export const pinScopePolicyV1=schema.$defs.Policy.const;
/** 🧭️ Whether an inherited pin is honoured (`inherit`), absent (`none`) or dropped, and why. */
export type PinScopeV1=(typeof pinScopePolicyV1.scopes)[number];
/** 🌳️ The environment of one process. */
export type PinEnvironmentV1=Readonly<Record<string,string|undefined>>;
/** 🔌️ What the decision reads of the process table: the identity of this process, the start of one pid and the pids of this process and its ancestors (nearest first, empty when unreadable). */
export type PinScopeProbeV1=Readonly<{own:ProcessIdentityV1;parent:number;start(pid:number):ProcessStartReadV1;ancestors(limit:number):readonly number[]}>;

/** 🔌️ The probe of the real process table: one listing of the parents only when the owner is neither this process nor its parent. */
export const systemPinScopeProbeV1=():PinScopeProbeV1=>({own:ownProcessIdentityV1(),parent:process.ppid,start:pid=>pid===process.pid?ownProcessIdentityV1().startMs:readProcessStartV1(pid),ancestors:limit=>systemAncestryV1(process.platform,process.pid,limit).map(row=>row.pid)});

/** 🏷️ The owner token a process stamps next to a pin it holds: `pid:startMs`, the name of the process together with its creation time so a reused pid is no owner. */
export const pinOwnerTokenV1=(identity:ProcessIdentityV1=ownProcessIdentityV1()):string=>`${identity.pid}:${identity.startMs}`;

/** 🔎️ Reads an owner token; undefined when it is not `pid:startMs`. */
export function parsePinOwnerV1(text:string|undefined):ProcessIdentityV1|undefined{
 const found=/^([1-9]\d{0,15}):([1-9]\d{0,15})$/u.exec(text??"");
 return found?{pid:Number(found[1]),startMs:Number(found[2])}:undefined;
}

/** ⚖️ Decides whether the pin in an environment belongs to the process that reads it: only a process that descends from the live owner of the pin (or is it) inherits; no pin variable at all is `none`, and every other case is a top-level command whose pin is dropped. A process table that cannot be read never keeps a pin.
 * @see ./🧪️tests/🔣️.json the language-agnostic vectors, ../📥️execution/🟦️.ts where a command resolves its pin */
export function pinScopeV1(environment:PinEnvironmentV1,probe:()=>PinScopeProbeV1=systemPinScopeProbeV1):PinScopeV1{
 if(!pinScopePolicyV1.scoped.some(name=>environment[name]))return"none";
 const owner=parsePinOwnerV1(environment[pinScopePolicyV1.owner]);
 if(!owner)return"ownerAbsent";
 const table=probe(),verdict=processIdentityVerdictV1(owner,table.start(owner.pid));
 if(verdict==="gone"||verdict==="reused")return"ownerGone";
 if(verdict==="unknown")return"ownerUnknown";
 if(owner.pid===table.own.pid||owner.pid===table.parent)return"inherit";
 const chain=table.ancestors(pinScopePolicyV1.ancestryLimit);
 return chain.length===0?"ownerUnknown":chain.includes(owner.pid)?"inherit":"notAncestor";
}

/** 🧹️ The environment a command starts from: the pin variables stay when its pin is inherited and are removed when the command is top-level, so it runs the current promotion. */
export function scopedPinEnvironmentV1<T extends PinEnvironmentV1>(environment:T,probe?:()=>PinScopeProbeV1):T|Readonly<Record<string,string|undefined>>{
 const scope=pinScopeV1(environment,probe);
 return scope==="inherit"||scope==="none"?environment:Object.fromEntries(Object.entries(environment).filter(([name])=>!pinScopePolicyV1.scoped.includes(name)));
}

/** 🪆️ Whether the command hands its pin to the processes it starts: false for a command without bounded run time (a dashboard, an MCP server, any `--watch`), because what it starts later is no work of the run that pinned.
 * @see ./🧪️tests/🔣️.json */
export function pinReachesChildrenV1(argv:readonly string[]):boolean{
 const separator=argv.indexOf("--"),own=separator<0?argv:argv.slice(0,separator),words=own.filter(word=>!word.startsWith("--")),verb=(words[0]==="repo"?words[1]:words[0])??"";
 return!pinScopePolicyV1.unbounded.verbs.includes(verb)&&!own.some(word=>pinScopePolicyV1.unbounded.flags.includes(word));
}

/** 🏷️ Stamps the pin variables of an environment with this process as their owner. */
export const ownedPinEnvironmentV1=<T extends PinEnvironmentV1>(environment:T,identity?:ProcessIdentityV1):T&Readonly<Record<string,string|undefined>>=>({...environment,[pinScopePolicyV1.owner]:pinOwnerTokenV1(identity)});

/** 🧱️ The environment a command gives the processes it starts: without any pin variable when the command is unbounded. */
export const childPinEnvironmentV1=(argv:readonly string[],environment:PinEnvironmentV1):PinEnvironmentV1=>pinReachesChildrenV1(argv)?environment:Object.fromEntries(Object.entries(environment).filter(([name])=>!pinScopePolicyV1.scoped.includes(name)));
