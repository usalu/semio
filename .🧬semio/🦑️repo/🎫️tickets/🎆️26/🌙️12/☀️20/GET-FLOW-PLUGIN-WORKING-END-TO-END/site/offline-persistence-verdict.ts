/** 🧾️ Independent outcomes for a saved edit, offline page and reconnected reload. */
export type OfflinePersistenceCaseV1=Readonly<{language:"en"|"de";offlineEdit:"passed"|"failed"|"not-run";coldOffline:"passed"|"unavailable"|"failed"|"not-run";onlineReload:"passed"|"failed"|"not-run"}>;

/** 🌐️ An explicit browser offline navigation failure is observed, not a general support claim. */
export function offlineNavigationFailureV1(message:string):"unavailable"|"failed"{
 return message.includes("net::ERR_INTERNET_DISCONNECTED")?"unavailable":"failed";
}

/** 🏁️ A complete bilingual proof requires every step and an unchanged candidate receipt. */
export function offlinePersistenceVerdictV1(cases:readonly OfflinePersistenceCaseV1[],receiptUnchanged:boolean):"passed"|"partial"|"failed"{
 if(!receiptUnchanged||cases.length!==2||new Set(cases.map(row=>row.language)).size!==2||!cases.some(row=>row.language==="en")||!cases.some(row=>row.language==="de"))return "failed";
 if(cases.some(row=>row.offlineEdit!=="passed"||row.onlineReload!=="passed"||(row.coldOffline!=="passed"&&row.coldOffline!=="unavailable")))return "failed";
 return cases.some(row=>row.coldOffline==="unavailable")?"partial":"passed";
}


/** 🧭️ Preserves the independent reconnect verdict after an unavailable or failed cold page. */
export async function runOfflinePersistenceCaseV1(language:"en"|"de",ports:Readonly<{offlineEdit:()=>Promise<void>;coldOffline:()=>Promise<"passed"|"unavailable">;onlineReload:()=>Promise<void>}>):Promise<OfflinePersistenceCaseV1&Readonly<{errors:Readonly<Partial<Record<"offlineEdit"|"coldOffline"|"onlineReload",string>>>}>>{
 const result:{language:"en"|"de";offlineEdit:"passed"|"failed"|"not-run";coldOffline:"passed"|"unavailable"|"failed"|"not-run";onlineReload:"passed"|"failed"|"not-run";errors:Partial<Record<"offlineEdit"|"coldOffline"|"onlineReload",string>>}={language,offlineEdit:"not-run",coldOffline:"not-run",onlineReload:"not-run",errors:{}};
 const message=(error:unknown)=>String(error instanceof Error?error.message:error).slice(0,2000);
 try{await ports.offlineEdit();result.offlineEdit="passed";}catch(error){result.offlineEdit="failed";result.errors.offlineEdit=message(error);return result;}
 try{result.coldOffline=await ports.coldOffline();}catch(error){result.coldOffline="failed";result.errors.coldOffline=message(error);}
 try{await ports.onlineReload();result.onlineReload="passed";}catch(error){result.onlineReload="failed";result.errors.onlineReload=message(error);}
 return result;
}
