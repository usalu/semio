import policy from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🪵️ Writes changed slice heartbeats while preserving original work and other messages. */
export function progressOutputV1(write:(text:string)=>void):(phase:string|undefined,text:string,observed?:boolean)=>void {
 let last:string|undefined;
 return (phase,text,observed)=>{if(phase!==policy.heartbeatPhase){write(text);return}if(policy.deduplicateUnobserved&&!observed&&text===last)return;last=text;write(text)};
}
