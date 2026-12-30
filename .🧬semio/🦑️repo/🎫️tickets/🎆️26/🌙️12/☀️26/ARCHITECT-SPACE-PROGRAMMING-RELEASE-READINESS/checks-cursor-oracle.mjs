import assert from "node:assert/strict";
let seed=0x5eeda123;
const rand=n=>{seed^=seed<<13;seed^=seed>>>17;seed^=seed<<5;return(seed>>>0)%n};
const word=()=>Array.from({length:rand(20)},()=>["a","😀","\n","\\","\"","ß","中"][rand(7)]).join("");
const size=s=>Buffer.byteLength(s,"utf8");
const fields=r=>size(r.code)+size(r.message)+(r.entityId===undefined?0:size(r.entityId))+(r.register===undefined?0:size(r.register));
function result(rows,maximum,prioritize,stepped){
 const head=`{"total":${rows.length},"findings":[`;let out=head,first=size(head),complete=true,phase=0,index=0;
 const append=r=>{const sep=+(size(out)>first),remaining=Math.max(0,maximum-size(out));if((stepped?fields(r):size(r.message))+sep+2>remaining)return false;const text=JSON.stringify(r);if(size(text)+sep+2>remaining)return false;out+=(sep?",":"")+text;return true};
 if(!stepped){complete=rows.every(append);if(!complete&&prioritize){out=head;for(const severity of ["error","warning","info"])for(const r of rows.filter(r=>r.severity===severity))append(r);}}
 else while(phase!==4){if(index===rows.length){index=0;phase=phase===0?4:phase+1;continue}const r=rows[index++];if(phase&&r.severity!==["","error","warning","info"][phase])continue;if(!append(r)&&phase===0){complete=false;if(prioritize){out=head;index=0;phase=1}else phase=4}}
 return [out+"]}",complete];
}
for(let n=0;n<5000;n++){const rows=Array.from({length:rand(36)},()=>({severity:["error","warning","info"][rand(3)],code:word(),message:word(),...(rand(2)?{entityId:word()}:{}),...(rand(2)?{register:word()}:{})}));const max=rand(1600);for(const prioritize of [false,true])assert.deepEqual(result(rows,max,prioritize,true),result(rows,max,prioritize,false));}
console.log("5000 randomized cases: stepped and prior result selection agree");
