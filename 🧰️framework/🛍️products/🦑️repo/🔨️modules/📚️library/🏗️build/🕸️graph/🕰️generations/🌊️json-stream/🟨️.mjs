import {types} from "node:util";
import {refuseBuildV1} from "../../../📖️texts/🟦️.ts";

function resolved(value,key){
 const type=typeof value;
 if(value!==null&&(type==="object"||type==="function"||type==="bigint")){
  const toJSON=value.toJSON;
  if(typeof toJSON==="function")value=toJSON.call(value,key);
 }
 if(value!==null&&typeof value==="object"&&types.isBoxedPrimitive(value)){
  if(types.isNumberObject(value))value=+value;
  else if(types.isStringObject(value))value=String(value);
  else if(types.isBooleanObject(value))value=Boolean.prototype.valueOf.call(value);
  else if(types.isBigIntObject(value))value=BigInt.prototype.valueOf.call(value);
 }
 return typeof value==="function"||typeof value==="symbol"?undefined:value;
}

function endOfPiece(text,start,size){
 let end=Math.min(text.length,start+size);
 if(end<text.length&&text.charCodeAt(end-1)>=0xd800&&text.charCodeAt(end-1)<=0xdbff&&text.charCodeAt(end)>=0xdc00&&text.charCodeAt(end)<=0xdfff)end++;
 return end;
}

function* quoted(text,size){
 if(text.length<=size){yield JSON.stringify(text);return;}
 yield '"';
 for(let at=0;at<text.length;){
  const end=endOfPiece(text,at,size);
  yield JSON.stringify(text.slice(at,end)).slice(1,-1);
  at=end;
 }
 yield '"';
}

function* tokens(value,unit,size){
 const active=new Set(),stack=[];
 let item=resolved(value,"");
 if(item===undefined)throw refuseBuildV1("missing","json.value-required");
 for(;;){
  if(item!==undefined){
   if(item!==null&&typeof item==="object"){
    if(active.has(item))throw TypeError("Converting circular structure to JSON");
    const array=Array.isArray(item),keys=array?undefined:Object.keys(item);
    stack.push({item,keys,count:array?item.length:keys.length,index:0,written:false});
    active.add(item);
    yield array?"[":"{";
   }else if(typeof item==="string")yield* quoted(item,size);
   else yield JSON.stringify(item);
   item=undefined;
  }
  if(!stack.length)return;
  const frame=stack[stack.length-1];
  if(frame.index===frame.count){
   stack.pop();active.delete(frame.item);
   yield (frame.written&&unit?"\n"+unit.repeat(stack.length):"")+(frame.keys?"}":"]");
   continue;
  }
  const key=frame.keys?frame.keys[frame.index]:String(frame.index);
  frame.index++;
  item=resolved(frame.item[key],key);
  if(item===undefined){
   if(frame.keys)continue;
   item=null;
  }
  if(frame.written)yield ",";
  frame.written=true;
  if(unit)yield "\n"+unit.repeat(stack.length);
  if(frame.keys){yield* quoted(key,size);yield unit?": ":":";}
 }
}

/** 🌊️ Streams standard JSON with bounded UTF-16 pieces, complete UTF-8 scalars and sequential backpressure. */
export async function writeJsonStreamV1(value,write,{indent=2,chunkCharacters=65536,signal}={}){
 if(!Number.isSafeInteger(indent)||indent<0||indent>10)throw refuseBuildV1("invalid","json.indent-out-of-range");
 if(!Number.isSafeInteger(chunkCharacters)||chunkCharacters<=0)throw RangeError("Positive JSON stream piece size required");
 signal?.throwIfAborted();
 let buffer="",pieces=0;
 for(const token of tokens(value," ".repeat(indent),chunkCharacters)){
  if(buffer.length+token.length<chunkCharacters){buffer+=token;continue;}
  for(let at=0;at<token.length;){
   const end=endOfPiece(token,at,chunkCharacters-buffer.length);
   buffer+=token.slice(at,end);at=end;
   if(buffer.length>=chunkCharacters){
    signal?.throwIfAborted();await write(buffer);buffer="";pieces++;
   }
  }
 }
 if(buffer){signal?.throwIfAborted();await write(buffer);pieces++;}
 return pieces;
}
