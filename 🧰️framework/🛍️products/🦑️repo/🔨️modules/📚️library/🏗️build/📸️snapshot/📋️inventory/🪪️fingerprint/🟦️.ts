/** 🔑️ Classifies POSIX execute permission and keeps Windows source snapshots mode-less. */
export const snapshotExecutableV1=(mode:bigint|number):boolean=>process.platform!=="win32"&&(Number(mode)&0o111)!==0;

/** 🪪️ Formats physical source identity without folding it into the raw content digest. */
export const snapshotIdentityV1=(size:string|bigint,modified:string|bigint,inode:string|bigint,executable:boolean,link?:string|null):string=>
 `${size}:${modified}:${inode}:${executable?"x":"-"}:${link??""}`;

/** 📎️ Reads the executable classification from a source fingerprint. */
export const snapshotFingerprintExecutableV1=(fingerprint:string):boolean=>fingerprint.split(":",4)[3]==="x";

/** 🔗️ Reads the link text, including any colons in the literal target. */
export const snapshotFingerprintLinkV1=(fingerprint:string):string=>fingerprint.split(":").slice(4).join(":");
