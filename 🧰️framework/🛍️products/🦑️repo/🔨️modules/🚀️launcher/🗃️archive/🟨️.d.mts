/** 📦️ Extracts one executable from a verified ZIP archive within the caller's byte limit. */
export function bunArchiveExecutable(archive:Buffer,member:string,maximum?:number):Buffer;
