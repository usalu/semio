import policySchema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 🪦️ The declared numbers and texts of the orphan watch.
 * @see ./🧬️schema/🔣️.json */
export const orphanPolicyV1=policySchema.$defs.Policy.const;
const aliveV1=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return(error as NodeJS.ErrnoException).code==="EPERM";}};

/** 🪦️ Tells whether the parent a process started under is gone: the process has another parent now (a POSIX process is adopted when its parent ends) or the parent no longer exists (the only sign on Windows). */
export function parentGoneV1(parent:number,current:number=process.ppid,alive:(pid:number)=>boolean=aliveV1):boolean{return current!==parent||!alive(parent);}

/** 👁️ Ends this process when its parent is gone: the sealed door is started by its trampoline, which supervises it and forwards its stop signals, so a trampoline that was killed without a chance to forward anything leaves a door that nobody waits for and that would run on beside the single-flight run of the same command. The stop is the terminate signal first (the command releases its leases and children as for any stop), a hard exit after the grace window; the watch never keeps the process alive. Returns the function that stops the watch.
 * @see ../🚦️trampoline/🟦️.ts who starts the door */
export function watchOrphanV1(options:Readonly<{parent?:number;pollMilliseconds?:number;graceMilliseconds?:number;gone?:()=>boolean;stop?:()=>void;write?:(text:string)=>void;languages?:readonly("en"|"de")[]}>={}):()=>void{
 const parent=options.parent??process.ppid,gone=options.gone??(()=>parentGoneV1(parent)),write=options.write??(text=>{try{process.stderr.write(text);}catch{}});
 const stop=options.stop??(()=>{process.kill(process.pid,"SIGTERM");setTimeout(()=>process.exit(orphanPolicyV1.stopExitCode),options.graceMilliseconds??orphanPolicyV1.graceMilliseconds).unref();});
 const timer=setInterval(()=>{if(!gone())return;clearInterval(timer);write((options.languages??["en","de"]).map(language=>orphanPolicyV1.texts[language]).join("\n")+"\n");stop();},options.pollMilliseconds??orphanPolicyV1.pollMilliseconds);
 timer.unref();
 return()=>clearInterval(timer);
}
