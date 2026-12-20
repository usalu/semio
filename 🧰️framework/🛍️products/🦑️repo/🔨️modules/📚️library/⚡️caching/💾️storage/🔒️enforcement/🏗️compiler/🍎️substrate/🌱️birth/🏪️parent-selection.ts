type SharedParentFactsV1=Readonly<{mounted:boolean;published:boolean;committed:boolean;geometry:boolean}>;
/** 🪺️ Selects only a mounted, durably published compiler parent of the declared geometry for authenticated inspection. @see ./🧪️tests/shared-parent.json */
export function sharedCompilerParentEligibleV1(facts:SharedParentFactsV1):boolean{return facts.mounted&&facts.published&&facts.committed&&facts.geometry;}
/** 🩺️ Requires a completed healthy inspection as well as eligibility. */
export function sharedCompilerParentCandidateV1(facts:SharedParentFactsV1&Readonly<{healthy:boolean}>):boolean{return sharedCompilerParentEligibleV1(facts)&&facts.healthy;}

/** 🔐️ Verifies the candidate within the authenticated shared recovery before lending it; a failed selected recovery never falls through to destructive birth. */
export async function trySharedCompilerParentV1<T,C>(facts:SharedParentFactsV1,recover:(body:(scope:C)=>Promise<T>)=>Promise<T>,verify:(scope:C)=>Promise<boolean>,body:(scope:C)=>Promise<T>):Promise<Readonly<{selected:false}>|Readonly<{selected:true;value:T}>>{
 if(!sharedCompilerParentEligibleV1(facts))return {selected:false};
 return {selected:true,value:await recover(async scope=>{if(!await verify(scope))throw Error("Verified shared compiler parent required");return body(scope);})};
}
