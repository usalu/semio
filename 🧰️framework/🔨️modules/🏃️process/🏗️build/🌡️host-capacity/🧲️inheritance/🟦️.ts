import {systemAncestryV1} from "../../../🪪️agent-sessions/🧭️ancestry/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import type {HostCapacityPolicyV1,HostGrantV1} from "../📏️decision/🟦️.ts";
import {hostCapacityDirectoryV1,readGrants} from "../🎫️gate/📖️status/🟦️.ts";

const protocol=schema.definitions.Protocol.const,carriedPrefix="SEMIO_HOST_CAPACITY",notCarried:ReadonlySet<string>=new Set([protocol.handoverEnvironment,protocol.marksEnvironment,protocol.requesterEnvironment]);

/** 🧲️ The facts of a grant that decide whether a nested process may borrow it. */
export type HostInheritableGrantV1=Pick<HostGrantV1,"id"|"pid"|"reservedMegabytes"|"lentSinceMs"|"nestedIn"|"quiet"|"foreign">;

/** 🧲️ The grant a process borrows from when its environment names none that lives: the live, whole, current-format grant of the nearest ancestor process (`ancestors` lists the pids from the parent upwards); of several grants of one process the larger, then the smaller id. A lent grant, a grant that itself leases from an ancestor, a quiet planning grant and a foreign row lend nothing. `undefined` when no ancestor holds one. A pure function that every language ports as written.
 * @see ./🧪️tests/🟦️.ts
 * @see ./🧪️tests/🐍️.py */
export function hostInheritedGrantV1(facts:Readonly<{ancestors:readonly number[];ledger:readonly HostInheritableGrantV1[]}>):string|undefined{
 const rank=(pid:number):number=>facts.ancestors.indexOf(pid);
 return facts.ledger.filter(row=>row.lentSinceMs===undefined&&row.nestedIn===undefined&&row.quiet!==true&&row.foreign===undefined&&rank(row.pid)>=0)
  .sort((left,right)=>rank(left.pid)-rank(right.pid)||right.reservedMegabytes-left.reservedMegabytes||(left.id<right.id?-1:1))[0]?.id;
}

/** 🧲️ The ports of {@link hostCapacityInheritanceV1}; each defaults to the real machine. */
export type HostInheritancePortsV1=Readonly<{directory?:string;now?:()=>number;ancestry?:(pid:number)=>readonly number[];grants?:(directory:string,nowMs:number,policy:HostCapacityPolicyV1)=>readonly HostGrantV1[]}>;

const ancestorsOfV1=(pid:number):readonly number[]=>{try{return systemAncestryV1(process.platform,pid,32).map(row=>row.pid).filter(row=>row!==pid);}catch{return [];}};

/** 🧲️ The capacity variables a process hands to a nested repo command so that it borrows from the grant its parent holds instead of asking the machine for a grant of its own (and counting the memory of its parent as held by other applications): every `SEMIO_HOST_CAPACITY*` variable of `environment` except the one-shot ones (handover, phase marks, requester), with the grant variable naming a live grant. A grant that `environment` names and that still lives is kept; a missing or dead one is replaced by the grant of the nearest ancestor process ({@link hostInheritedGrantV1}) and its stale plan dropped (`undefined`), so the child reads the budget from the grant row itself. Answers nothing for a switched-off gate, never throws and reads the ledger without reclaiming anything.
 * @see ./🧪️tests/🟦️.ts */
export function hostCapacityInheritanceV1(environment:Readonly<Record<string,string|undefined>>,policy:HostCapacityPolicyV1,ports:HostInheritancePortsV1={}):Readonly<Record<string,string|undefined>>{
 if(!policy.enabled||environment[protocol.switchEnvironment]==="off")return Object.freeze({});
 const carried:Record<string,string|undefined>=Object.fromEntries(Object.entries(environment).filter((entry):entry is [string,string]=>entry[0].startsWith(carriedPrefix)&&!notCarried.has(entry[0])&&typeof entry[1]==="string"));
 try{
  const directory=ports.directory??hostCapacityDirectoryV1(environment),at=(ports.now??Date.now)(),ledger=(ports.grants??((root,nowMs,rules)=>readGrants(root,nowMs,rules,undefined,undefined,false)))(directory,at,policy),named=environment[protocol.grantEnvironment];
  if(named!==undefined&&ledger.some(row=>row.id===named&&row.foreign===undefined))return Object.freeze(carried);
  const found=hostInheritedGrantV1({ancestors:(ports.ancestry??ancestorsOfV1)(process.pid),ledger});
  return Object.freeze(found===undefined?carried:{...carried,[protocol.grantEnvironment]:found,[protocol.planEnvironment]:undefined});
 }catch{return Object.freeze(carried);}
}
