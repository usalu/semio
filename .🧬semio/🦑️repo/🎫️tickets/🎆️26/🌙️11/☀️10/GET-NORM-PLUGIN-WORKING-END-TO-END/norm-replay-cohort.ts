const full = ["norm", "norm-energy", "norm-eurocode", "norm-eurocode-materials", "norm-eurocode-structural"] as const;
const all = new Set(["din4108", "din16798", "din18599", ...Array.from({length:10},(_,i)=>`en199${i}`), "iso16757", "vdi3805"]);
const structural = new Set(["en1992", "en1994"]);

/** 🎯️ The exact component cohort admitted by an explicit replay scope. */
export function normReplayComponentsV1(scope:string|undefined):readonly string[] {
 if(scope===undefined||scope==="full")return full;
 if(scope==="structural")return ["norm-eurocode-structural"];
 throw Error("Unknown Norm replay cohort");
}

/** 🛂️ Refuses routes outside the selected cohort, including empty and repeated selections. */
export function selectNormReplayCohortV1(scope:string|undefined,ids:readonly string[]):readonly string[] {
 const components=normReplayComponentsV1(scope),allowed=scope==="structural"?structural:all;
 if(ids.length===0||new Set(ids).size!==ids.length||ids.some(id=>!allowed.has(id)))throw Error("Distinct Norm routes within the selected replay cohort are required");
 return components;
}

/** 🔒️ Verifies an isolated module root contains exactly its selected components and declared support. */
export function requireNormReplayContentsV1(entries:readonly string[],components:readonly string[],support:readonly string[]):void {
 const allowed=new Set([...components,...support]);
 if(entries.some(entry=>!allowed.has(entry))||components.some(entry=>!entries.includes(entry)))throw Error("Replay module root contains unselected or missing components");
}
