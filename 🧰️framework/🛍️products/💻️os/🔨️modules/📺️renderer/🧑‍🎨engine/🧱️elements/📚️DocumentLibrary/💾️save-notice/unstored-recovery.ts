/** 💾️ Uses the verified portable exporter for an unstored program's recovery. */
export async function saveUnstoredPortableV1<T>(owner: Readonly<{handle:T;instanceId:number}> | null, exportPortable: ((handle:T,instanceId:number)=>Promise<"saved"|"failed"|"too-large">) | undefined): Promise<boolean> {
  if (owner === null || exportPortable === undefined) throw new Error("browser-document.portable-export-unavailable");
  return await exportPortable(owner.handle, owner.instanceId) === "saved";
}
