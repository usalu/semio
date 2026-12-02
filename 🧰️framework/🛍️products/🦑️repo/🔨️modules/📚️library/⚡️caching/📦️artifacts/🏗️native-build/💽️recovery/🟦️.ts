import { isDiskFullV1 } from "../../../../../../../../🔨️modules/🏃️process/🆓️free-space/💽️disk-full/🟦️.ts";

/** 🔎️ Recognizes only Cargo compiler failures carrying a disk-full condition. */
export const isArtifactCompilerFullV1=(error:unknown):boolean=>error instanceof Error&&error.message.startsWith("Cargo artifact build failed:")&&isDiskFullV1(error);

/** 💽️ Reopens only a failed Cargo compiler attempt once after bounded collection and cancellation checks. */
export async function retryArtifactCompilerFullV1<T>(run:()=>Promise<T>,ports:Readonly<{check():void;recover():Promise<void>}>):Promise<T>{
 try{return await run();}catch(error){if(!isArtifactCompilerFullV1(error))throw error;}
 ports.check();await ports.recover();ports.check();return run();
}
