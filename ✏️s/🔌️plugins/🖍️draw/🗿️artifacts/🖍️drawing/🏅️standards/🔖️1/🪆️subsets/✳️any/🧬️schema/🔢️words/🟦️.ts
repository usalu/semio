/** 🔢️ The model form of a wire record: every authored number is a Binary64 word. The wire form (JSON schema, mutations) keeps plain numbers and its parsers own the ranges. */
import {binary64,binary64Value,type Binary64} from "@semio-tech/framework/value/ieee754";

export type DrawingWords<T>=T extends number?Binary64:T extends string|boolean|null|undefined?T:{[K in keyof T]:DrawingWords<T[K]>};

/** 🧮️ Captures every number of a wire record as its word. */
export function drawingWordsOf<T>(value:T):DrawingWords<T>{
  if(typeof value==="number")return binary64(value) as DrawingWords<T>;
  if(Array.isArray(value))return value.map(item=>drawingWordsOf(item)) as DrawingWords<T>;
  if(value!==null&&typeof value==="object")return Object.fromEntries(Object.entries(value).map(([key,item])=>[key,drawingWordsOf(item)])) as DrawingWords<T>;
  return value as DrawingWords<T>;
}

/** 📤️ The wire view of a model record; a plain number is refused because the model holds words only. */
export function drawingWordNumbers(value:unknown):unknown{
  if(typeof value==="number")throw new Error("drawing.model.number-not-a-word");
  if(value!==null&&typeof value==="object"&&"bits" in value&&typeof value.bits==="bigint")return binary64Value({bits:value.bits});
  if(Array.isArray(value))return value.map(drawingWordNumbers);
  if(value!==null&&typeof value==="object")return Object.fromEntries(Object.entries(value).map(([key,item])=>[key,drawingWordNumbers(item)]));
  return value;
}

/** 🛂️ Admits a model record through its wire parser and returns it in words. */
export function admitDrawingWords<T>(value:unknown,parse:(wire:unknown)=>T):DrawingWords<T>{
  return drawingWordsOf(parse(drawingWordNumbers(value)));
}
