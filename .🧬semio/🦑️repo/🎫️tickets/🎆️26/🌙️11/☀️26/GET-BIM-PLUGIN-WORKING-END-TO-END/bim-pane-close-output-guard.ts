const ackKeys=["windowSelectionAck","mountedDownloadAck","naturalSourceAck","originalMediaAck"] as const;
const ingressKeys=new Set<string>([...ackKeys,"kind","cursor","fault"]);
const none=(value:unknown):boolean=>value===undefined||value===null||!!value&&typeof value==="object"&&!Array.isArray(value)&&Object.keys(value).length===1&&Object.hasOwn(value,"tag")&&(value as {tag?:unknown}).tag==="none";

/** 🚧 Refuses control-turn output channels that lack pane-epoch publication accounting. */
export function assertPaneCloseControlOutput(raw:unknown):void {
 if(!raw||typeof raw!=="object"||Array.isArray(raw))throw Error("pane-close-output-invalid");
 const value=raw as Record<string,unknown>;
 if(!Array.isArray(value.effects)||value.effects.length!==0||!Array.isArray(value.presence)||value.presence.length!==0||!none(value.nextWake))throw Error("pane-close-output-untracked");
 if(value.commandIngress!==undefined&&value.commandIngress!==null){
  if(typeof value.commandIngress!=="object"||Array.isArray(value.commandIngress))throw Error("pane-close-output-invalid");
  const ingress=value.commandIngress as Record<string,unknown>;
  if(Object.keys(ingress).some(key=>!ingressKeys.has(key))||ackKeys.some(key=>!none(ingress[key])))throw Error("pane-close-output-untracked");
 }
}
