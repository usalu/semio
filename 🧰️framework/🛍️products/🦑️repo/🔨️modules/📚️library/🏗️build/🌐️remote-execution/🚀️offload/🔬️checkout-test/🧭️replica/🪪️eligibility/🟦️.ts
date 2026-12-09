import policy from "./🔣️.json" with {type:"json"};

/** 🪪️ What the fleet store says about one worker's readiness: its liveness (`ready` only while the record is fresh and says ready), the platform it recorded and the code of the refusal it publishes (`blockingRefusals` of the rules keep a worker from gate work whatever it polls: a launcher that refuses every command is not healed by polling). */
export type PeerRecordV1=Readonly<{liveness:string;platform:string|null;refusal?:string|null}>;

/** 📡️ What the live poll of a worker at the scheduler carries: how long ago it polled, the digest of the sealed code it runs and its platform key (operating system, architecture and toolchain build). */
export type PeerPollV1=Readonly<{ageSeconds:number;code:string|null;platform:string|null}>;

/** 🧾️ Everything known about one worker, and what this machine runs itself (`code` and `platform` of its own poll). */
export type PeerEvidenceV1=Readonly<{origin:string;record?:PeerRecordV1;poll?:PeerPollV1}>;
export type PeerExpectationV1=Readonly<{code:string|null;platform:string|null}>;

export type PeerReasonV1="record"|"poll"|"record-stale"|"poll-stale"|"code-differs"|"code-unknown"|"platform-differs"|"no-evidence"|"launcher-refused";
export type PeerEligibilityV1=Readonly<{eligible:boolean;reason:PeerReasonV1;en:string;de:string}>;

const text=(language:"en"|"de",reason:PeerReasonV1,fields:Record<string,string>):string=>(policy.messages[language] as Record<string,string>)[reason]!.replace(/\{(\w+)\}/gu,(_,name:string)=>fields[name]??"?");

/** 🪪️ Whether a worker may be given gate work: its readiness record does not publish a blocking refusal (a stale launcher), and it is fresh and says ready, or it polls live (at most `maximumPollAgeSeconds` ago) with the very sealed code digest and platform key this machine carries. A stale or missing record alone never makes a worker eligible, and a poll without a digest on either side is not trusted.
 * @see ./🐍️.py the independent reading of the same table
 * @see ./🔣️.json */
export function checkoutPeerEligibilityV1(evidence:PeerEvidenceV1,expect:PeerExpectationV1,maximumPollAgeSeconds:number=policy.maximumPollAgeSeconds):PeerEligibilityV1{
 const {origin,record,poll}=evidence,fields=(extra:Record<string,string>={}):Record<string,string>=>({origin,liveness:record?.liveness??"-",refusal:record?.refusal??"-",age:String(Math.round(poll?.ageSeconds??0)),maximum:String(maximumPollAgeSeconds),...extra});
 const answer=(eligible:boolean,reason:PeerReasonV1):PeerEligibilityV1=>({eligible,reason,en:text("en",reason,fields()),de:text("de",reason,fields())});
 if(record?.refusal!==undefined&&record.refusal!==null&&(policy.blockingRefusals as readonly string[]).includes(record.refusal))return answer(false,"launcher-refused");
 if(record?.liveness==="ready")return answer(true,"record");
 if(poll===undefined)return answer(false,record===undefined?"no-evidence":"record-stale");
 if(poll.ageSeconds>maximumPollAgeSeconds)return answer(false,"poll-stale");
 if(poll.code===null||expect.code===null||poll.platform===null||expect.platform===null)return answer(false,"code-unknown");
 if(poll.code!==expect.code)return answer(false,"code-differs");
 if(poll.platform!==expect.platform)return answer(false,"platform-differs");
 return answer(true,"poll");
}

/** 📡️ Reads the polls and the own expectation out of the machine rows of the scheduler load table (`origin`, `platform.key`, seconds since its last poll, the sealed code digest of its agent when it reports one). A machine without a row has no poll; the own row gives what this machine runs. */
export function peerPollsFromMachinesV1(machines:readonly Readonly<{origin:string;platform:Readonly<{key:string}>;ageSeconds:number;code?:string}>[],own:string):Readonly<{own:PeerExpectationV1;polls:ReadonlyMap<string,PeerPollV1>}>{
 const polls=new Map<string,PeerPollV1>();
 for(const row of machines)polls.set(row.origin,{ageSeconds:row.ageSeconds,code:row.code??null,platform:row.platform.key});
 const mine=polls.get(own);
 return {own:{code:mine?.code??null,platform:mine?.platform??null},polls};
}
