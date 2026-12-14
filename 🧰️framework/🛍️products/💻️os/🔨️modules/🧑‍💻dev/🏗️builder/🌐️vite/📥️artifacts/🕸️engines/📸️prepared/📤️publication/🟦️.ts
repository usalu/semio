/** 🧾️ Binds the exact produced output inventory and retained source cut to publication commit. */
export function preparedRendererPublicationOptionsV1(view:Readonly<{inventory:Readonly<{files:readonly Readonly<{name:string;sha256:string}>[]}>;recheck():Promise<void>}>,recheckCut:()=>void):Readonly<{expectedDigests:ReadonlyMap<string,string>;beforeCommit:()=>Promise<void>}>{
 const expectedDigests=new Map(view.inventory.files.map(row=>[row.name,row.sha256] as const));
 return {expectedDigests,beforeCommit:async()=>{recheckCut();await view.recheck();recheckCut();}};
}
