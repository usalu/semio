import type {ChildProcess} from "node:child_process";
import schema from "./🧬️schema/🔣️.json";

/** 🛬️ Calls `listener` exactly once when a child has ended: on `close`, or a bounded time after `exit` when a pipe never ends (a grandchild holds it, or the runtime never reports its end), giving the pipes up. Use it wherever `close` alone would be awaited without an end. */
export function onChildEndV1(child:ChildProcess,listener:(code:number|null,signal:NodeJS.Signals|null)=>void,drainMilliseconds:number=schema.const.drainMilliseconds):void{
 let ended=false,timer:ReturnType<typeof setTimeout>|undefined;
 const end=(code:number|null,signal:NodeJS.Signals|null):void=>{if(ended)return;ended=true;clearTimeout(timer);listener(code,signal);};
 child.once("close",end);
 child.once("exit",(code,signal)=>{if(!ended)timer=setTimeout(()=>{child.stdout?.destroy();child.stderr?.destroy();end(code,signal);},drainMilliseconds);});
}
