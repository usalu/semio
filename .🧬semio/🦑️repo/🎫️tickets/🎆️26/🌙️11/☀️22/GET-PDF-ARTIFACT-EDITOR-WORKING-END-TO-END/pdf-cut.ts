import {join,resolve} from "node:path";

/** 🔏️ Binds a completed Cargo observation to the held PDF source root. */
export function validPdfCutObservation(root:string,observation:Readonly<{cwd:string;manifest:string;status:number;cancelled:boolean;command:string}>,manifest:string=join(root,"🌎️hub","Cargo.toml")):boolean{
 return resolve(root)===root&&observation.command==="cargo"&&observation.status===0&&!observation.cancelled&&observation.cwd===root&&observation.manifest===manifest;
}
