import {useShellScopeOptional} from "@semio-tech/ui/elements/ShellScope";

/** 👻️ A controller's preview channel, scoped to its shell when one is present. */
export type PreviewChannel=string|Readonly<{controllerId:string}>;
const channels=new WeakMap<object,Map<string,PreviewChannel>>();

/** 🪪️ Interns one controller channel per shell; standalone surfaces keep their controller key. */
export function previewChannelV1(scope:object|null,controllerId:string):PreviewChannel{
 if(scope===null)return controllerId;
 let byController=channels.get(scope);if(!byController){byController=new Map();channels.set(scope,byController);}
 let channel=byController.get(controllerId);if(!channel){channel=Object.freeze({controllerId});byController.set(controllerId,channel);}return channel;
}

/** 🐚️ Shares preview gestures among one controller's panes inside its shell. */
export function usePreviewChannel(controllerId:string):PreviewChannel{return previewChannelV1(useShellScopeOptional(),controllerId);}

/** 🎯️ Registers the pane hit tests of each preview channel; retiring an old pane cannot remove its replacement. */
export function createPreviewHosts(){
 const channels=new Map<PreviewChannel,Map<string,Readonly<{hitTest:(x:number,y:number)=>boolean}>>>();
 return {
  register(channel:PreviewChannel,hostId:string,hitTest:(x:number,y:number)=>boolean):()=>void{
   let hosts=channels.get(channel);if(!hosts){hosts=new Map();channels.set(channel,hosts);}const entry={hitTest};hosts.set(hostId,entry);const owned=hosts;
   return()=>{if(owned.get(hostId)!==entry)return;owned.delete(hostId);if(owned.size===0&&channels.get(channel)===owned)channels.delete(channel);};
  },
  containsPoint(channel:PreviewChannel,x:number,y:number):boolean{
   for(const entry of channels.get(channel)?.values()??[])if(entry.hitTest(x,y))return true;return false;
  },
 };
}
