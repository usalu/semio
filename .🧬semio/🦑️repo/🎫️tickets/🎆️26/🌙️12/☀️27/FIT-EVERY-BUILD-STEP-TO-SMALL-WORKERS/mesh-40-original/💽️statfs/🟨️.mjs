import {statfsSync} from "node:fs";
import {fileURLToPath} from "node:url";

/** 📍️ The file this reader was loaded from: the installers of the boot program and of the fleet gate copy exactly this file next to the program that imports it.
 * @see ./🧬️schema/🔣️.json */
export const statfsReaderFileV1=fileURLToPath(import.meta.url);

/** 💽️ The host `statfs` row of a path (`bigint` asks for the exact counters); the one place that calls the host, built from node built-ins only so the installed standalone programs can load it without the repository.
 * @see https://nodejs.org/api/fs.html#fsstatfssyncpath-options */
export function readStatfsSyncV1(path,options){
 return options?.bigint===true?statfsSync(path,{bigint:true}):statfsSync(path);
}

/** 🆓️ The bytes available to an unprivileged process on a volume: `bavail` blocks of `bsize` bytes. */
export const statfsFreeBytesOfRowV1=row=>Number(row.bavail)*Number(row.bsize);

/** 📊️ The size of a volume and the bytes in use on it: `blocks` minus `bfree` blocks of `bsize` bytes. */
export function statfsVolumeBytesOfRowV1(row){
 const size=Number(row.bsize),total=Number(row.blocks)*size;
 return {volumeBytes:total,usedBytes:total-Number(row.bfree)*size};
}

/** 🆓️ The bytes available on the volume of a path; throws when the volume cannot be read. */
export const statfsFreeBytesSyncV1=path=>statfsFreeBytesOfRowV1(readStatfsSyncV1(path));

/** 📊️ The size of the volume of a path and the bytes in use on it; throws when the volume cannot be read. */
export const statfsVolumeBytesSyncV1=path=>statfsVolumeBytesOfRowV1(readStatfsSyncV1(path));
