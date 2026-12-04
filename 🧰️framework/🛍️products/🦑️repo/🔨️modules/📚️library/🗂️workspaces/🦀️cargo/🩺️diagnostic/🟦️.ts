import {stripVTControlCharacters} from "node:util";

/** 🩺️ Keeps the first Cargo or runtime error ahead of setup and terminal context from nested output. */
export function preparationDiagnosticV1(text:string):string{
 const plain=stripVTControlCharacters(text);
 if(plain.length<=4096)return plain;
 const match=/^(?:error(?:\[[^\]\n]+\])?|(?:Syntax|Type|Reference|Range)?Error):/m.exec(plain);
 if(!match)return plain.slice(0,2046)+"\n…\n"+plain.slice(-2047);
 return plain.slice(match.index,match.index+2000)+"\n…\n"+plain.slice(0,1020)+"\n…\n"+plain.slice(-1020);
}
