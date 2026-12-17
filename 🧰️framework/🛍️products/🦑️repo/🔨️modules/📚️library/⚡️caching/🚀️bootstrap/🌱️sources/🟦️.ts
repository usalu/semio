/** 📸️ Keeps a finite pinned Nx launch on its issued source while machine storage stays with its original checkout. */
export function nxSourceLaunchV1(machine:string,source:string,graph:boolean,watch:boolean,environment:Readonly<Record<string,string|undefined>>):{cwd:string;watchedRoot:string;environment:Record<string,string|undefined>}{
 const pinned=source!==machine;
 if(pinned&&(!graph||watch))throw Error("Pinned Nx execution requires an inherited graph and a finite launch");
 return {cwd:source,watchedRoot:source,environment:{...environment,SEMIO_WORKSPACE_ROOT:source,NX_WORKSPACE_ROOT:source,NX_WORKSPACE_ROOT_PATH:source,...pinned?{NX_DAEMON:"false"}:{}}};
}
