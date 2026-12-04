/** 🏠️ Checks the original live-root acceptance coordinates before any owned operation. */
export function liveRootAcceptedV1(mode:string,snapshot:string|undefined,marker:boolean,roots:readonly string[]):boolean{return mode==="release"&&snapshot==="off"&&!marker&&roots.length===4&&roots.every(root=>root===roots[0]);}

/** 🎯 Accepts the exact Hub release target with its optional explicit release configuration. */
export function liveReleaseSelectionAcceptedV1(selection:readonly string[]):boolean {
  const [command,operation,target,configuration]=selection;
  return command==="repo"&&operation==="run"&&target==="os-hub-ts:test-authenticated-cad"&&
    (selection.length===3||(selection.length===4&&configuration==="--configuration=release"));
}
