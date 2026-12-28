import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./overflow-cases.json" with {type:"json"};
import {reactHostPort,setReactHostPort} from "../../🔌️Ports/⚛️react/🟦️.ts";
import {useOverflowTabStop} from "../focus.ts";

test("only overflowing requested axes gain a keyboard tab stop",()=>{
 const db=new Database(":memory:"),previous=reactHostPort,oldResize=globalThis.ResizeObserver,oldMutation=globalThis.MutationObserver;let update:()=>void=()=>{},clean=()=>{};
 class Resize {constructor(fn:()=>void){update=fn} observe(){} disconnect(){}};class Mutation {constructor(_fn:()=>void){} observe(){} disconnect(){}};
 globalThis.ResizeObserver=Resize as never;globalThis.MutationObserver=Mutation as never;setReactHostPort({...previous,useLayoutEffect:(fn:()=>void|(()=>void))=>{clean=fn()??(()=>{})}} as never);
 try{for(const row of cases){let attr:string|null=null;const view={clientWidth:row.width,scrollWidth:row.scrollWidth,clientHeight:row.height,scrollHeight:row.scrollHeight,children:[],querySelector:()=>null,get tabIndex(){return attr===null?-1:Number(attr)},set tabIndex(v:number){attr=String(v)},hasAttribute:()=>attr!==null,removeAttribute:()=>{attr=null}};useOverflowTabStop({current:view as never},row.axis as "horizontal"|"vertical"|"both");const oracle=db.query("select ((?1 != 'horizontal' and ?2 > ?3) or (?1 != 'vertical' and ?4 > ?5)) overflow").get(row.axis,row.scrollHeight,row.height,row.scrollWidth,row.width) as {overflow:number};expect(Boolean(oracle.overflow)).toBe(row.expected);expect(view.tabIndex===0).toBe(row.expected);view.scrollWidth=view.clientWidth;view.scrollHeight=view.clientHeight;update();expect(view.hasAttribute()).toBe(false);clean();}
 let attr='-1';const explicit={tabIndex:-1,hasAttribute:()=>true,removeAttribute:()=>{attr='removed'},querySelector:()=>null};useOverflowTabStop({current:explicit as never},'both',-1);expect(attr).toBe('-1');
 }finally{setReactHostPort(previous);globalThis.ResizeObserver=oldResize;globalThis.MutationObserver=oldMutation;db.close();}
});
