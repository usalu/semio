import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=Object.freeze({...schema.definitions.Policy.const}),refused=new RegExp(policy.refusedPattern,"u"),compiled=new RegExp(policy.compileFailurePattern,"u"),other=new RegExp(policy.otherFailurePattern,"u");

/** 📜️ The authored constants of the capacity verdict of a Cargo run. */
export const CARGO_CAPACITY_REFUSAL_POLICY_V1=policy;

/** 🔭️ Counts what the output of one Cargo run says about its failures: the units the compiler broker refused for lack of memory (`exit status: 75`), the units that failed to compile, and every other error line. */
export type CargoCapacityObserverV1=Readonly<{line:(text:string)=>void;refused:()=>number;onlyCapacity:()=>boolean}>;

/** 🔭️ Reads Cargo output line by line; a run failed only for capacity when at least one unit was refused and every failed unit was one of them and no other error line appeared.
 * @see ./🧪️tests/🟦️.ts */
export function createCargoCapacityObserverV1():CargoCapacityObserverV1{
 let units=0,failed=0,others=0;
 return Object.freeze({line:(text:string)=>{if(refused.test(text))units++;else if(compiled.test(text))failed++;else if(other.test(text))others++;},refused:()=>units,onlyCapacity:()=>units>0&&failed<=units&&others===0});
}

/** 🚦️ The exit status and the notice of a finished Cargo run: a failed run whose failures were all capacity refusals ends as NOT RUN (`notRunExit`, retry later) with a notice in the language; every other run keeps its status and says nothing. */
export function settleCargoCapacityV1(observer:CargoCapacityObserverV1,status:number,command:string,language:"en"|"de"):Readonly<{status:number;notice?:string}>{
 if(status===0||!observer.onlyCapacity())return Object.freeze({status});
 return Object.freeze({status:policy.notRunExit,notice:schema.definitions.Messages.const[language].notRun.replace("{command}",command).replace("{units}",String(observer.refused()))});
}
