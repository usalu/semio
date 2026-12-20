import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
const protocol=schema.definitions.Protocol.const;

/** 🧮 Bounds adaptive tokens by the process CPU allowance and the admission load ceiling. */
export function hostJobCpuCeilingV1(logicalCores:number,availableCores:number,perCoreCeiling:number):number{
 return Math.min(logicalCores*perCoreCeiling,logicalCores,availableCores);
}


/** 🪙️ How many job tokens a running Cargo may use: the jobs its grant booked, grown toward the jobs it asked for while the cores our observed CPU use leaves free allow it, and shrunk back (never under the booked jobs) when they run out. A pure function; the session of `repo cargo` resizes its jobserver with the answer. `busy` is the number of cores the host's observed CPU use keeps busy (our own compilers included), `ceiling` the effective CPU ceiling for the session, `cpuPerJob` the cores one job books; growth keeps `growSpareJobs` jobs of room free, shrinking starts when the room is that far overdrawn.
 * @see ./🦀️.rs (`job_tokens`)
 * @see ../../🧪️tests/🪙️job-tokens/🔣️.json */
export function hostJobTokensV1(facts:Readonly<{booked:number;preferred:number;current:number;busy:number;ceiling:number;cpuPerJob:number}>):number{
 const booked=Math.max(1,facts.booked),preferred=Math.max(booked,Math.min(facts.preferred,Math.floor(facts.ceiling/Math.max(1,facts.cpuPerJob)))),current=Math.min(preferred,Math.max(booked,facts.current)),spare=protocol.growSpareJobs,room=Math.floor((facts.ceiling-facts.busy)/Math.max(1,facts.cpuPerJob));
 const target=room-spare>0?current+room-spare:room<-spare?current+room+spare:current;
 return Math.min(preferred,Math.max(booked,Math.trunc(target)));
}
