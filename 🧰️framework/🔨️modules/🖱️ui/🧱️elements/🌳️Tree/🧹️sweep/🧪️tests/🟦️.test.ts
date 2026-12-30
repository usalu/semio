import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { JSDOM } from "jsdom";
import cases from "./cases.json" with {type:"json"};
import { startTreeRowActionSweepV1,treeRowActionSweepAttributesV1 } from "../🟦️.ts";

test.each(cases)("$id", async row=>{
 const dom=new JSDOM('<div role="tree"><button id="a"></button><button id="b"></button><button id="c"></button><button id="foreign"></button><button id="disabled" aria-disabled="true"></button><button id="secondary"></button></div><div role="tree"><button id="other-scope"></button></div>');
 try{
  const {document,MouseEvent}=dom.window;
  const batches:string[][]=[];
  const attach=(id:string)=>{const el=document.getElementById(id)!;for(const [key,value] of Object.entries(treeRowActionSweepAttributesV1({key:id==="foreign"?"different":"tool",member:id,commit:members=>batches.push([...members])})))el.setAttribute(key,value);return el;};
  for(const id of ["a","b","c","foreign","disabled","secondary","other-scope"])attach(id);
  let under:HTMLElement|null=null;
  Object.defineProperty(document,"elementFromPoint",{value:()=>under});
  const pointer=(type:string,id:number)=>{const e=new MouseEvent(type,{bubbles:true,cancelable:true,clientX:5,clientY:5});Object.defineProperty(e,"pointerId",{value:id});document.dispatchEvent(e);};
  const first=document.getElementById("a")!;
  startTreeRowActionSweepV1(first,1,{key:"tool",member:"a",commit:members=>batches.push([...members])});
  for(const id of row.sequence){under=document.getElementById(id);pointer("pointermove",id==="secondary"?2:1);}
  pointer(row.end,1);
  expect(batches).toEqual(row.expected.length?[row.expected]:[]);
  expect(document.querySelectorAll("[data-swept]").length).toBe(0);
  using db=new Database(":memory:");
  expect(db.query(`select json_group_array(value) as ids from (select value from json_each(?1) where value in ('a','b','c') group by value order by min(key))`).get(JSON.stringify(["a",...row.sequence]))).toEqual({ids:JSON.stringify(row.end==="pointercancel"?["a","b"]:row.expected.length?row.expected:["a"])});
  const click=new MouseEvent("click",{bubbles:true,cancelable:true,detail:1});
  first.dispatchEvent(click);
  expect(click.defaultPrevented).toBe(row.expected.length>0);
 }finally{dom.window.close();}
});
