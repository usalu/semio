/** 🧾️ The file contents this process has already proven to compile. */
export type SealedProofsV1=Readonly<{unproven:<T extends Readonly<{path:string;sha256:string}>>(files:readonly T[],compiler?:string)=>readonly T[];prove:(files:readonly Readonly<{path:string;sha256:string}>[],compiler?:string)=>void}>;

/** 🧾️ Remembers which file, path and compiler identity passed strict parsing and syntax checking.
 * @see ./🧪️tests/🟦️.ts
 * @see ../📤️promotion/🟦️.ts `resolveSealedImplementationV1` */
export function sealedProofsV1():SealedProofsV1{
 const proven=new Set<string>(),key=(file:Readonly<{path:string;sha256:string}>,compiler:string)=>compiler+"\0"+file.sha256+"\0"+file.path;
 return Object.freeze({unproven:(files,compiler="")=>files.filter(file=>!proven.has(key(file,compiler))),prove:(files,compiler="")=>{for(const file of files)proven.add(key(file,compiler));}});
}
