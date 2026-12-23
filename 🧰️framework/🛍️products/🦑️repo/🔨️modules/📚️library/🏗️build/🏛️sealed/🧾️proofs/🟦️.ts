/** 🧾️ The file contents this process has already proven to compile. */
export type SealedProofsV1=Readonly<{unproven:<T extends Readonly<{path:string;sha256:string}>>(files:readonly T[])=>readonly T[];prove:(files:readonly Readonly<{path:string;sha256:string}>[])=>void}>;

/** 🧾️ Remembers which files passed the strict parse and the syntax check. The verdict depends on the bytes and the path alone, so the later entries of one publication, which hold mostly the same files, neither parse them nor copy their text again.
 * @see ./🧪️tests/🟦️.ts
 * @see ../📤️promotion/🟦️.ts `resolveSealedImplementationV1` */
export function sealedProofsV1():SealedProofsV1{
 const proven=new Set<string>(),key=(file:Readonly<{path:string;sha256:string}>)=>file.sha256+"\0"+file.path;
 return Object.freeze({unproven:files=>files.filter(file=>!proven.has(key(file))),prove:files=>{for(const file of files)proven.add(key(file));}});
}
