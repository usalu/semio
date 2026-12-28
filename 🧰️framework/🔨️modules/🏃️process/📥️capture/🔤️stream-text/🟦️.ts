import {StringDecoder} from "node:string_decoder";

type ByteSourceV1=Readonly<{on(event:"data",listener:(chunk:Buffer|string)=>void):unknown;once(event:"end",listener:()=>void):unknown}>;

/** 🔤️ Hands `take` the UTF-8 text of a byte stream: a character cut at a chunk border stays whole, what is incomplete at the end arrives as U+FFFD. The stream keeps yielding bytes to its other listeners.
 * @see ./🧬️schema/🔣️.json the `Vectors` definition */
export function onStreamTextV1(stream:ByteSourceV1|null|undefined,take:(text:string)=>void):void{
 if(!stream)return;
 const decoder=new StringDecoder("utf8"),emit=(text:string):void=>{if(text!=="")take(text);};
 stream.on("data",chunk=>emit(typeof chunk==="string"?chunk:decoder.write(chunk)));
 stream.once("end",()=>emit(decoder.end()));
}
