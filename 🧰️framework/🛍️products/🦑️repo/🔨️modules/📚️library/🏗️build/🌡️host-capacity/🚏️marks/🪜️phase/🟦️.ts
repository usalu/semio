/** 🚏️ Records which phase is running, for phase sizing and learning at the owning grant. */
export async function markBuildCapacityPhaseV1(phase:"assembly"|"plan"|"rebuild"|"execution",environment:Readonly<Record<string,string|undefined>>=process.env):Promise<boolean>{
 if(environment["SEMIO_HOST_CAPACITY_GRANT"]===undefined)return false;
 if(environment["SEMIO_HOST_CAPACITY_PHASE_MARKS"]==="off")return false;
 return(await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts")).markHostCapacityPhaseV1(environment,phase);
}
