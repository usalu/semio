/** 🗂️ Identifies directories reserved for incremental snapshot coordination. */
export function snapshotIncrementalDirectoryV1(name:string,incremental:Readonly<{lane:string;queueSuffix:string}>):boolean{
 return name===incremental.lane||name===incremental.lane+incremental.queueSuffix||name===incremental.lane+".readers";
}
