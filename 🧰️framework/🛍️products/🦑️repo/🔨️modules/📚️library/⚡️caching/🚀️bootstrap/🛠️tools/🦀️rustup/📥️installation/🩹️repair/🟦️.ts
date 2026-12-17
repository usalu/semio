import {lstat,rm} from "node:fs/promises";
import {join} from "node:path";

/** 🩹️ Whether the error output of a Rustup call says that the installed toolchain itself is damaged (its manifest is missing, its compiler cannot be read, a component is gone), as opposed to a network, permission or disk fault that a reinstall would not cure. The markers are the closed `Protocol.brokenToolchainMarkers` of the schema.
 * @see ../../🧬️schema/🔣️.json
 * @see https://github.com/rust-lang/rustup/blob/1.29.0/src/errors.rs */
export const rustupToolchainBrokenV1=(output:string,markers:readonly string[]):boolean=>markers.some(marker=>output.includes(marker));

/** 🩹️ Removes a damaged toolchain generation so the following `rustup toolchain install` installs it from scratch instead of answering `unchanged`: the toolchain directory under `<home>/toolchains` and its `<home>/update-hashes/<toolchain>` file. It goes when `force` is set (the reinstall check failed with a broken-toolchain marker) or when the directory exists without the channel manifest (an interrupted install). Answers whether anything was removed; nothing is touched for an absent or complete toolchain, and a repeated call is a no-op.
 * @see ../../🧬️schema/🔣️.json */
export async function repairRustupToolchainV1(directory:string,home:string,toolchain:string,manifest:readonly string[],hashes:string,force=false):Promise<boolean>{
 const present=await lstat(directory).then(()=>true,error=>{if((error as NodeJS.ErrnoException).code==="ENOENT")return false;throw error;});
 if(!present)return false;
 if(!force&&await lstat(join(directory,...manifest)).then(()=>true,error=>{if((error as NodeJS.ErrnoException).code==="ENOENT")return false;throw error;}))return false;
 await rm(directory,{recursive:true,force:true});
 await rm(join(home,hashes,toolchain),{force:true});
 return true;
}
