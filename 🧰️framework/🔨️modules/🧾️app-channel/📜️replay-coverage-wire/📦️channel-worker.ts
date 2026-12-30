import {encodeAppCommand,decodeAppCommand} from '../🎛️command-codec/🟦️.ts';
import {encodeAppFrame,decodeAppFrame} from '../🎞️frame-codec/🟦️.ts';
self.onmessage=(event:MessageEvent)=>{const {direction,wire}=event.data;try{const bytes=new Uint8Array(wire);const result=direction==='command'?encodeAppCommand(decodeAppCommand(bytes)):encodeAppFrame(decodeAppFrame(bytes));self.postMessage({wire:result});}catch(error){self.postMessage({error:String(error)});}};
