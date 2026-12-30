import {test, expect} from "bun:test";
type Edge = readonly [string,number,number];
const graph:Record<string,readonly Edge[]>={
 first:[["literal",1,0],["opcode",1,0],["literalLength",1,0]],
 next:[["opcode",1,0]],
 following:[["literal",0,0],["literal",1,0],["opcode",1,0],["literalLength",1,0]],
 literalLength:[["literalLength",1,0],["literal",1,0],["complete",1,0]],
 literal:[["literal",1,1],["next",1,1]],
 opcode:[["offset",0,0],["matchLength",0,0],["complete",0,0]],
 matchLength:[["matchLength",1,0],["offset",1,0]],
 offset:[["wideOffset",1,0],["match",1,0]],
 wideOffset:[["match",1,0]],
 match:[["match",0,1],["following",0,1]]
};
function longest(state:string,input:number,output:number,memo=new Map<string,number>()):number{
 if(state==="complete")return 0;
 const key=[state,input,output].join(":");if(memo.has(key))return memo.get(key)!;
 const possible=graph[state]!.filter(([,i,o])=>i<=input&&o<=output);
 const max=possible.length?Math.max(...possible.map(([s,i,o])=>1+longest(s,input-i,output-o,memo))):1;
 memo.set(key,max);return max;
}
test("finite-state overapproximation never exceeds the derived byte-credit bound",()=>{
 for(let input=0;input<=8;input++)for(let output=0;output<=8;output++)
  expect(longest("first",input,output)).toBeLessThanOrEqual(2*(input+output)+1);
});
