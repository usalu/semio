import schema from "./🧬️schema/🔣️.json" with {type:"json"};

type Roots=Readonly<{repositoryRoot:string;originalRoot:string;sourceRoot:string}>;
type Usage=Readonly<{bytes:number;maximumBytes:number}>;
const policy=schema.definitions.Policy.const;
const bounded=(value:string,maximum:number):string=>{const chars=Array.from(value);return chars.length>maximum?chars.slice(0,maximum).join("")+"…":value;};

/** 🧾️ Retains the original failure while reporting the last actual funding measurement and issued roots. */
export function repositoryDependencyFundingFailureV1(error:unknown,stage:"retire"|"measure",usage:Usage,roots:Roots):Error{
 const relation=roots.repositoryRoot===roots.originalRoot?"same":"distinct",source=roots.sourceRoot===roots.repositoryRoot?"repository":roots.sourceRoot===roots.originalRoot?"original":"other",text=error instanceof Error?error.message:String(error),quote=(value:string)=>JSON.stringify(bounded(value,policy.maximumRootCharacters));
 const cause=error instanceof Error?error.cause:undefined,row=cause&&typeof cause==="object"?cause as Record<string,unknown>:undefined,fresh=stage==="measure"&&row?.version===1&&row.purpose==="current-artifact-funding-usage"&&row.authority===false&&typeof row.bytes==="number"&&Number.isSafeInteger(row.bytes)&&row.bytes>=0&&typeof row.maximumBytes==="number"&&Number.isSafeInteger(row.maximumBytes)&&row.maximumBytes>=0?{bytes:row.bytes,maximumBytes:row.maximumBytes}:undefined,measured=fresh??usage;
 const wrapped=new Error(`Dependency bootstrap funding stage=${stage} roots=${relation} source=${source} repository=${quote(roots.repositoryRoot)} original=${quote(roots.originalRoot)} sourceRoot=${quote(roots.sourceRoot)} observation=${fresh?"refusal":"prior"} observed=${measured.bytes} maximum=${measured.maximumBytes}: ${bounded(text,policy.maximumCauseCharacters)}`,{cause:error});
 if(error&&typeof error==="object"){const code=Object.getOwnPropertyDescriptor(error,"code");if(code&&"value"in code&&(typeof code.value==="string"||typeof code.value==="number"))Object.defineProperty(wrapped,"code",{value:code.value,enumerable:true});}
 return wrapped;
}

/** 📉️ Restores funding only through eligible retirements and retains the hard measurement. */
export function repositoryDependencyBootstrapFundingV1(artifact:Readonly<{observe:()=>Promise<Usage>;measure:()=>Promise<unknown>}>,retire:()=>Promise<boolean>,maximum:number,roots:Roots,signal:AbortSignal):()=>Promise<void>{
 let retired=0;
 return async()=>{
  let observed=await artifact.observe();
  while(observed.bytes>observed.maximumBytes&&retired<maximum){
   let removed:boolean;try{removed=await retire();}catch(error){if(signal.aborted)throw error;throw repositoryDependencyFundingFailureV1(error,"retire",observed,roots);}
   if(!removed)break;retired++;observed=await artifact.observe();
  }
  if(observed.bytes>observed.maximumBytes)try{await artifact.measure();}catch(error){if(signal.aborted)throw error;throw repositoryDependencyFundingFailureV1(error,"measure",observed,roots);}
 };
}
