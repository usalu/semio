import {ownedCommandExitCodeV1,type OwnedCommandOutcome} from "../../../🎛️owned-execution/📪️outcome/🟦️.ts";

/** 🩺️ The most compiler errors a failed build prints and the most characters of one. */
export const WASM_FAILURE_POLICY_V1=Object.freeze({maximumErrors:5,maximumErrorCharacters:600,maximumStderrLines:8});

/** 🩺️ The evidence of one compiler child: its last compiler errors from Cargo's JSON stream (stdout) and its last plain stderr lines. */
export type WasmFailureTailV1=Readonly<{line(text:string,stream:"stdout"|"stderr"):void;errors():readonly string[];stderr():readonly string[]}>;

/** 🩺️ Keeps the last compiler errors of a JSON message stream (`level` error, `rendered` text else `message`) and the last plain stderr lines, bounded by {@link WASM_FAILURE_POLICY_V1}; a line that is not JSON is plain text of its stream. */
export function createWasmFailureTailV1():WasmFailureTailV1{
 const rules=WASM_FAILURE_POLICY_V1,errors:string[]=[],plain:string[]=[];
 const keep=(rows:string[],text:string,limit:number):void=>{rows.push(text.slice(0,rules.maximumErrorCharacters));if(rows.length>limit)rows.shift();};
 return Object.freeze({
  line(text,stream){
   const trimmed=text.trim();if(trimmed==="")return;
   if(trimmed.startsWith("{")){
    try{
     const value=JSON.parse(trimmed) as {reason?:string;message?:{level?:string;rendered?:string;message?:string}};
     const message=value.reason==="compiler-message"?value.message:undefined;
     if(message!==undefined&&(message.level==="error"||message.level==="error: internal compiler error"))keep(errors,(message.rendered??message.message??"").trim(),rules.maximumErrors);
     return;
    }catch{}
   }
   if(stream==="stderr")keep(plain,trimmed,rules.maximumStderrLines);
  },
  errors:()=>[...errors],
  stderr:()=>[...plain],
 });
}

/** 🩺️ The lines, English then German, that say why a compiler child failed: the signal and exit status that ended it, who sent the signal when known (`sender`), the last compiler errors and the last stderr lines. */
export function wasmFailureLinesV1(input:Readonly<{label:string;outcome:OwnedCommandOutcome;sender?:string;tail:Pick<WasmFailureTailV1,"errors"|"stderr">}>):readonly string[]{
 const code=ownedCommandExitCodeV1(input.outcome),signal=input.outcome.signal,sender=input.sender===undefined?"":` (${input.sender})`;
 const head=signal===null
  ?[`[${input.label}] the compiler failed with exit status ${code} / der Compiler schlug mit Exit-Status ${code} fehl`]
  :[`[${input.label}] the compiler was killed by ${signal}, exit status ${code}${sender} / der Compiler wurde durch ${signal} beendet, Exit-Status ${code}${sender}`];
 const errors=input.tail.errors(),plain=input.tail.stderr();
 return Object.freeze([
  ...head,
  ...errors.length>0?[`[${input.label}] last compiler errors / letzte Compilerfehler:`,...errors.flatMap(text=>text.split("\n").map(row=>`[${input.label}]   ${row}`))]:[],
  ...errors.length===0&&plain.length>0?[`[${input.label}] last stderr lines / letzte stderr-Zeilen:`,...plain.map(row=>`[${input.label}]   ${row}`)]:[],
  ...errors.length===0&&plain.length===0?[`[${input.label}] the compiler printed no error / der Compiler gab keinen Fehler aus`]:[],
 ]);
}
