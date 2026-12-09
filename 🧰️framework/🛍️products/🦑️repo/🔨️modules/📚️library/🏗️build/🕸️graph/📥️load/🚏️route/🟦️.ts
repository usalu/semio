/** 🚏️ The folder a graph read takes its authority from: the owner registry, the membership of the owners, the source authority and the lock state are files of the project, so a read bound to a held snapshot takes every one of them from the same immutable cut as the project source and never from the working tree, which a peer edits while the read runs; a read of the live tree takes the workspace itself. Stores, caches, publications and the native image stay with the original workspace (`root`).
 * @see ../../../📸️snapshot/📌️read/🟦️.ts `snapshotWorkerV1` */
export const buildGraphAuthorityRootV1=(root:string,sourceRoot?:string):string=>sourceRoot??root;

/** 🚏️ Whether the sealed generation of the live workspace may answer a read: never for a read bound to a held snapshot (a generation is built from, and keyed by, the working tree, so it would answer with the half-landed state the cut was taken to avoid) and never for the baseline read, which is the independent oracle of a generation. A bound read is answered by the inference over the cut alone.
 * @see ../🟦️.ts `loadBuildGraphOnceV1` */
export const buildGraphGenerationReadV1=(request:Readonly<{baseline?:boolean;sourceRoot?:string}>):boolean=>request.baseline!==true&&request.sourceRoot===undefined;
