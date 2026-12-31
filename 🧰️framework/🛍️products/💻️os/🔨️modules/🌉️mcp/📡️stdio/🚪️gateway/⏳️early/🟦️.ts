import type {Readable} from "node:stream";
import schema from "../../🎫️session/🧬️schema/🔣️.json" with {type:"json"};

type EarlyInput={signal:AbortSignal;endReason:Error;dispose():void;prepend(bytes:Uint8Array):void;handoff():void;settle():Promise<Uint8Array|undefined>;resume():void};
const owners=new WeakMap<Readable,EarlyInput>();

/** 🧷️ Owns bounded stdin until the MCP gateway accepts the same byte stream. */
export function beginEarlyMcpInputV1(input:Readable,maximumBytes:number=schema.definitions.Policy.const.maximumInputChunkBytes):EarlyInput{
 if(owners.has(input)||!Number.isSafeInteger(maximumBytes)||maximumBytes<1)throw Error("One bounded early MCP input owner required");
 const controller=new AbortController(),chunks:Buffer[]=[],endReason=Error("MCP client input ended");let size=0,live=true;
 const stop=(reason:unknown)=>{if(!controller.signal.aborted)controller.abort(reason);input.pause();};
 const data=(value:Buffer|string)=>{const bytes=Buffer.isBuffer(value)?value:Buffer.from(value);if(size+bytes.length>maximumBytes){stop(Error("Early MCP input exceeds the declared input bound"));return;}chunks.push(bytes);size+=bytes.length;};
 const end=()=>stop(endReason),error=(cause:Error)=>stop(cause);
 const detach=()=>{if(!live)return;live=false;input.pause();input.off("data",data);input.off("end",end);input.off("close",end);input.off("error",error);owners.delete(input);};
 const owner:EarlyInput={signal:controller.signal,endReason,dispose:detach,prepend(bytes){if(!live)throw Error("Live early MCP input owner required");if(size+bytes.length>maximumBytes){stop(Error("Early MCP input exceeds the declared input bound"));return;}chunks.unshift(Buffer.from(bytes));size+=bytes.length;},handoff(){controller.signal.throwIfAborted();detach();if(size)input.unshift(Buffer.concat(chunks,size));},async settle(){input.pause();await new Promise(done=>setTimeout(done,20));return input.readableLength>0||controller.signal.aborted&&controller.signal.reason!==endReason?undefined:Buffer.concat(chunks,size);},resume(){if(live&&!controller.signal.aborted)input.resume();}};
 owners.set(input,owner);input.on("data",data);input.once("end",end);input.once("close",end);input.once("error",error);
 if(input.destroyed||input.readableEnded)end();else input.resume();
 return owner;
}

/** ⏮️ Places the native consumed prelude before already-buffered client bytes. */
export function prependEarlyMcpInputV1(input:Readable,bytes:Uint8Array):boolean{const owner=owners.get(input);if(!owner)return false;owner.prepend(bytes);return true;}
/** 🤝️ Transfers exactly one ordered input stream to the gateway. */
export function handoffEarlyMcpInputV1(input:Readable):void{owners.get(input)?.handoff();}
/** 🧺️ Stops reading and yields every byte this process took from the input so far; the owner keeps them, so a launch that goes on loses nothing. `undefined` when they cannot all be yielded: the stream still buffers some, or the input broke its bound or failed. It never calls `read`, which in Bun starts another native read whose bytes a replaced process would lose. */
export async function settleEarlyMcpInputV1(input:Readable):Promise<Uint8Array|undefined>{const owner=owners.get(input);return owner?owner.settle():Buffer.alloc(0);}
/** ▶️ Reads on after `settleEarlyMcpInputV1`. */
export function resumeEarlyMcpInputV1(input:Readable):void{owners.get(input)?.resume();}
