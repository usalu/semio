/** 📜️ Starts the look for half-sent changes on the hub and runs until it is ended: `📜️script.ts <repository root>`. Exit code 3 on a machine that is not the hub, 4 while it already runs. Nothing starts it by itself.
 * @see ../🔌️adapters/🟦️.ts `runHalfSetsV1` */
import {resolve} from "node:path";
import {runHalfSetsV1} from "../🔌️adapters/🟦️.ts";

if(import.meta.main){
 const stop=new AbortController();
 for(const name of ["SIGINT","SIGTERM"] as const)process.once(name,()=>stop.abort());
 const end=await runHalfSetsV1(resolve(process.argv[2]??process.cwd()),stop.signal,line=>console.error(`${line.en} / ${line.de}`));
 process.exit(end==="stopped"?0:end==="not-the-hub"?3:4);
}
