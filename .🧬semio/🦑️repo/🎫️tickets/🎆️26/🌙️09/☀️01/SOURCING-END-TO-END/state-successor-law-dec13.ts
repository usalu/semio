import {test,expect} from "bun:test";
import cases from "./state-successor-cases-dec13.json";

type Input=(typeof cases.cases)[number]["input"];
type State={successor:boolean;physical:boolean;charge:boolean};
const writers=new WeakSet<object>();
function issuedWriter():object{const token=Object.freeze({});writers.add(token);return token;}
function turn(input:Input,state:State,stop:string,writer:object):string{
 const s=input.source,c=input.candidate;
 if(!writers.has(writer)||JSON.stringify(input.observed)!==JSON.stringify(s)||!input.emptyBefore||!input.emptyAfter||!c.durable||c.source!==s.backing||c.allocation!==s.allocation||c.sequence!==s.sequence)return "refused";
 state.successor=true;
 if(stop==="successor")return "retry";
 state.physical=true;
 if(stop==="physical")return "retry";
 state.charge=false;
 return "retired";
}
test("state replacement requires authenticated custody and supports interrupted settlement",()=>{
 for(const row of cases.cases){
  const state={successor:false,physical:false,charge:true};
  const writer=row.input.writer?issuedWriter():{writer:true};
  expect(turn(row.input,state,row.input.stop,writer),row.name).toBe(row.expected);
  if(row.expected==="refused")expect(state).toEqual({successor:false,physical:false,charge:true});
  if(row.expected==="retry"){
   expect(state.charge).toBe(true);
   expect(state.successor).toBe(true);
   const snapshot={...state};
   expect(turn(row.input,state,"none",{writer:true})).toBe("refused");
   expect(state).toEqual(snapshot);
   expect(turn(row.input,state,"none",issuedWriter())).toBe("retired");
  }
  if(row.expected!=="refused")expect(state).toEqual({successor:true,physical:true,charge:false});
 }
});
