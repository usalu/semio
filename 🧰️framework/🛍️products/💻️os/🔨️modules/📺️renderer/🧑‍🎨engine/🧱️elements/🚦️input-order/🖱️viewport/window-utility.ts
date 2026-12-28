/** 🖱️ Resolves the owning window's live utility before routing viewport input. */
import {useCallback,useContext,useEffect,useRef,useSyncExternalStore,type RefObject} from "../../⚛️react-port/🟦️.ts";
import {useShellScopeOptional} from "@semio-tech/ui-react";
import {inputBarrierForRootV1,heldEventCopyV1} from "../🟦️.ts";
import {useHeldInputFlushV1} from "../⚛️use/🟦️.ts";
import {captureEditorSurfaceOwner} from "../../⌨️editor-input/🟦️.ts";
import {WindowActiveUtilityContext,type ActiveInputReadV1,type ActiveInputReaderV1} from "../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";

type Register=Readonly<{surfaceId:string;utilityId:string|null|undefined;read?:ActiveInputReaderV1<string|null>;readTool?:ActiveInputReaderV1<string|null>}>;
/** 🧭️ A written window choice, including an explicit clear, precedes the app tool and the published scene. */
export function resolveWindowUtilityV1(register:Register|null,surface:string,published:string|undefined,fallback:string):string{
 if(!register||register.surfaceId!==surface)return published??fallback;
 const utility=register.read?.();
 if(utility&&(utility.value!==null||utility.generation>0))return utility.value??fallback;
 if(register.utilityId!==undefined)return register.utilityId??fallback;
 const tool=register.readTool?.();
 if(tool&&(tool.value!==null||tool.generation>0))return tool.value??fallback;
 return published??fallback;
}
const stamp=(value:ActiveInputReadV1<string|null>|undefined)=>value?JSON.stringify([value.value,value.generation,value.revision,value.pending]):"";
/** 🔔️ Subscribes each pane to its own window register and shared app tool. */
export function useWindowUtilitySourceV1(surface:string,published:string|undefined,fallback:string){
 const register=useContext(WindowActiveUtilityContext),owned=register?.surfaceId===surface?register:null;
 const subscribe=useCallback((notify:()=>void)=>{const a=owned?.read?.subscribe?.(notify),b=owned?.readTool?.subscribe?.(notify);return()=>{a?.();b?.();};},[owned]);
 const snapshot=useCallback(()=>stamp(owned?.read?.())+"|"+stamp(owned?.readTool?.()),[owned]);
 useSyncExternalStore(subscribe,snapshot,snapshot);
 const readUtility=useCallback(()=>resolveWindowUtilityV1(register,surface,published,fallback),[register,surface,published,fallback]);
 return {activeUtility:readUtility(),readUtility};
}
/** 🎯️ Reads the current register again at pointer time, including before the next scene publication. */
export function useWindowUtilityV1(root:RefObject<HTMLElement|null>,surface:string,published:string|undefined,fallback:string):()=>string{
 const register=useContext(WindowActiveUtilityContext),scope=useShellScopeOptional(),local=useRef({}),barrier=inputBarrierForRootV1(scope?.rootRef??local.current),queue=useHeldInputFlushV1(barrier,undefined),{readUtility}=useWindowUtilitySourceV1(surface,published,fallback);
 useEffect(()=>{const host=root.current;if(!host)return;const pointers=new Set<number>();const take=(event:Event)=>{const pointer=event as PointerEvent,id=pointer.pointerId,owned=register?.surfaceId===surface,waiting=owned&&(register.read?.().pending||register.readTool?.().pending);if(!waiting&&!pointers.has(id))return;const target=event.target;if(!(target instanceof Element)||!host.contains(target))return;const owns=captureEditorSurfaceOwner(host,target),copy=heldEventCopyV1(event),press=event.type==="pointerdown";if(!queue.held.offer({press,deliver:()=>{if(!owns())return "gone";target.dispatchEvent(copy);return "used";}},event.type==="pointermove"&&pointer.buttons===0))return;if(press)pointers.add(id);if(event.type==="pointerup"||event.type==="pointercancel")pointers.delete(id);event.stopImmediatePropagation();if(event.cancelable)event.preventDefault();};const types=["pointerdown","pointermove","pointerup","pointercancel"];for(const type of types)host.addEventListener(type,take,true);return()=>{for(const type of types)host.removeEventListener(type,take,true);};},[root,register,surface,queue]);
 return readUtility;
}
