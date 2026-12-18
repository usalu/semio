import protocol from "../🧬️background.json" with {type:"json"};

/** 🫥️ Whether this process is a detached promotion nobody waits for (the group promoter, the refresh worker): its tooling publication asks for memory in the `background` class, which holds back none of the work of the fleet.
 * @see ../../🔁️promoter/🎟️capacity/🟦️.ts */
export function backgroundPromotionV1(environment:Readonly<Record<string,string|undefined>>):boolean{return environment[protocol.environment]==="1";}

/** 🧹️ Removes inherited scheduling authority from a detached promotion. */
export function backgroundPromotionEnvironmentV1(environment:Readonly<Record<string,string|undefined>>):Record<string,string|undefined>{
 const next={...environment,[protocol.environment]:"1"};
 for(const key of ["SEMIO_HOST_CAPACITY_GRANT","SEMIO_HOST_CAPACITY_PLAN","SEMIO_HOST_CAPACITY_HANDOVER","SEMIO_HOST_CAPACITY_REQUESTER","SEMIO_HOST_CAPACITY_PHASE_MARKS","SEMIO_SCHEDULED_JOB"])delete next[key];
 return next;
}

/** 🛂️ Runs only after an independent full grant is issued and restores inherited process state. */
export async function runAdmittedPromotionV1<T>(environment:NodeJS.ProcessEnv,minimum:number,admit:(body:(handle:Readonly<{bypassed:boolean;reservedMegabytes:number;environment:Readonly<Record<string,string>>}>)=>Promise<T>)=>Promise<T>,body:(environment:NodeJS.ProcessEnv)=>Promise<T>):Promise<T>{
 return admit(async handle=>{if(handle.bypassed||handle.reservedMegabytes<minimum)throw Error("Background promotion requires its own capacity reservation");const previous=Object.fromEntries(Object.keys(handle.environment).map(key=>[key,process.env[key]]));try{Object.assign(process.env,handle.environment);return await body({...environment,...handle.environment});}finally{for(const[key,value]of Object.entries(previous))if(value===undefined)delete process.env[key];else process.env[key]=value;}});
}

/** 🎟️ Admits speculative promotion before source staging without invoking the repository launcher. */
export async function withBackgroundPromotionCapacityV1<T>(environment:NodeJS.ProcessEnv,stageMegabytes:number,body:(environment:NodeJS.ProcessEnv)=>Promise<T>):Promise<T>{
 const [{withHostCapacityV1,hostCapacityDirectoryV1,newHostCapacityIdV1},{BUILD_HOST_CAPACITY_POLICY_V1,createCapacityControlV1},{readHostWardenStateV1}]=await Promise.all([import("../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts"),import("../../../🌡️host-capacity/🎛️control/🟦️.ts"),import("../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts")]);
 const clean=backgroundPromotionEnvironmentV1(environment),megabytes=stageMegabytes*protocol.reservationStageMultiple,waiting=createCapacityControlV1(),directory=hostCapacityDirectoryV1(clean);
 if(environment[protocol.environment]!=="1")delete clean[protocol.environment];
 try{return await runAdmittedPromotionV1(clean,megabytes,work=>withHostCapacityV1({directory,policy:BUILD_HOST_CAPACITY_POLICY_V1,request:{id:newHostCapacityIdV1(),operation:"command",priority:"speculative",minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,minimumMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1,retainReservation:true,label:"sealed background promotion"},control:waiting.control,environment:clean,warden:()=>readHostWardenStateV1(directory),immediate:true},work),body);}finally{waiting.dispose();}
}

/** 📖️ Optional capture is only initiated by a read-only status request. */
export function backgroundRefreshCommandV1(argv:readonly string[]):boolean{
 const separator=argv.indexOf("--"),repo=separator<0?argv:argv.slice(0,separator),words=repo.filter(word=>!word.startsWith("--")),args=words[0]==="repo"?words.slice(1):words;
 return args.length===2&&["capacity","leases","fleet","scheduler","limits"].includes(args[0]!)&&args[1]==="status";
}

