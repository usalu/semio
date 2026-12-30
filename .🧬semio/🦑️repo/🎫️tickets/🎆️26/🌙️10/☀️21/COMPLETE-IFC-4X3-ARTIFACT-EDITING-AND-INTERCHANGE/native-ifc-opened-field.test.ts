import {expect,test} from "bun:test";
import {JSDOM} from "jsdom";
import {Database} from "bun:sqlite";
import cases from "./native-ifc-opened-field-cases.json";
import {fillOwnedDetailsText} from "./native-ifc-opened-field.ts";
const scope={spaceId:"space",documentId:"doc",instanceId:"instance",windowId:"window"};
const selector='[role="tree"] [data-ui-node-key="sd-0123456789abcdef-text"]';

test("bounded owner checks actual Details DOM and preimage",async()=>{
 const db=new Database(":memory:");
 const oracle=db.query(`SELECT json_extract(?1,'$.count')=1 AND json_extract(?1,'$.role')='editor' AND json_extract(?1,'$.space')='space' AND json_extract(?1,'$.document')='doc' AND json_extract(?1,'$.instance')='instance' AND json_extract(?1,'$.window')='window' AND json_extract(?1,'$.kind')='s.stdio.window.snapshot-details' AND json_extract(?1,'$.tree')=1 AND json_extract(?1,'$.key')='sd-0123456789abcdef-text' AND json_extract(?1,'$.type')='text' AND json_extract(?1,'$.disabled')=0 AND json_extract(?1,'$.readonly')=0 AND json_extract(?1,'$.ariaDisabled')=0 AND json_extract(?1,'$.preimage')='old' AND json_extract(?1,'$.bytes')<=1020 AND json_extract(?1,'$.chars')<=8192 AND json_extract(?1,'$.revoked')=0 accepted`);
 for(const row of cases){
  const dom=new JSDOM('<section data-surface-role="editor" data-surface-space-id="space" data-surface-document-id="doc" data-surface-session-instance-id="instance" data-surface-window-id="window" data-surface-window-kind-id="s.stdio.window.snapshot-details"><div role="tree"><input type="text" data-ui-node-key="sd-0123456789abcdef-text" value="old"></div></section>');
  const d=dom.window.document,s=d.querySelector("section")!,tree=d.querySelector("[role=tree]")!,input=d.querySelector("input")!;
  switch(row.mutation){
   case "viewer":s.setAttribute("data-surface-role","viewer");break;case "document":s.setAttribute("data-surface-document-id","other");break;case "space":s.setAttribute("data-surface-space-id","other");break;case "instance":s.setAttribute("data-surface-session-instance-id","other");break;case "window":s.setAttribute("data-surface-window-id","other");break;case "kind":s.setAttribute("data-surface-window-kind-id","other");break;case "tree":tree.removeAttribute("role");break;case "key":input.setAttribute("data-ui-node-key","other");break;case "password":input.type="password";break;case "readonly":input.readOnly=true;break;case "disabled":input.disabled=true;break;case "aria-disabled":tree.setAttribute("aria-disabled","true");break;case "preimage":input.value="changed";break;case "duplicate":tree.appendChild(input.cloneNode(true));break;
  }
  let fills=0,disposed=0,revoked=row.mutation==="cancelled";
  const one=async(sel:string)=>{const all=d.querySelectorAll(sel);if(all.length!==1)throw Error("Interaction requires exactly one element");return {elementHandle:async()=>({evaluate:async(fn:Function,arg:unknown)=>fn(all[0],arg),fill:async(v:string)=>{fills++;(all[0] as HTMLInputElement).value=v},dispose:async()=>{disposed++}})}};
  const check=()=>{if(revoked)throw Error("closed")};
  const value=row.mutation==="overlong"?"a".repeat(8193):row.mutation==="utf8"?"é".repeat(511):"new";
  const observed={count:d.querySelectorAll(selector).length,role:s.getAttribute("data-surface-role"),space:s.getAttribute("data-surface-space-id"),document:s.getAttribute("data-surface-document-id"),instance:s.getAttribute("data-surface-session-instance-id"),window:s.getAttribute("data-surface-window-id"),kind:s.getAttribute("data-surface-window-kind-id"),tree:!!input.closest("[role=tree]"),key:input.getAttribute("data-ui-node-key"),type:input.type,disabled:input.disabled,readonly:input.readOnly,ariaDisabled:!!input.closest("[aria-disabled=true]"),preimage:input.value,bytes:new TextEncoder().encode(value).length,chars:value.length,revoked};
  expect(Boolean((oracle.get(JSON.stringify(observed)) as {accepted:number}).accepted),row.id).toBe(row.accepted);
  let accepted=true;try{await fillOwnedDetailsText(one as never,check,selector,scope,"old",value,15000,8192,1020)}catch{accepted=false}
  expect(accepted,row.id).toBe(row.accepted);expect(fills,row.id).toBe(row.accepted?1:0);
  if(row.accepted){expect(input.value).toBe("new");expect(disposed).toBe(1)}
  dom.window.close();
 }
 db.close();
});

test("scope loss after fill never reports success",async()=>{
 const dom=new JSDOM('<section data-surface-role="editor" data-surface-space-id="space" data-surface-document-id="doc" data-surface-session-instance-id="instance" data-surface-window-id="window" data-surface-window-kind-id="s.stdio.window.snapshot-details"><div role="tree"><input data-ui-node-key="sd-0123456789abcdef-text" value="old"></div></section>');
 const d=dom.window.document,input=d.querySelector("input")!,section=d.querySelector("section")!;let disposed=0;
 const one=async()=>({elementHandle:async()=>({evaluate:async(fn:Function,arg:unknown)=>fn(input,arg),fill:async(v:string)=>{input.value=v;section.setAttribute("data-surface-document-id","other")},dispose:async()=>{disposed++}})});
 await expect(fillOwnedDetailsText(one as never,()=>{},selector,scope,"old","new",1000,8192,1020)).rejects.toThrow();expect(disposed).toBe(1);dom.window.close();
});

test("owner cancellation after fill is reported and the handle is released",async()=>{
 const dom=new JSDOM('<section data-surface-role="editor" data-surface-space-id="space" data-surface-document-id="doc" data-surface-session-instance-id="instance" data-surface-window-id="window" data-surface-window-kind-id="s.stdio.window.snapshot-details"><div role="tree"><input data-ui-node-key="sd-0123456789abcdef-text" value="old"></div></section>');
 const input=dom.window.document.querySelector("input")!;let disposed=0,revoked=false;
 const one=async()=>({elementHandle:async()=>({evaluate:async(fn:Function,arg:unknown)=>fn(input,arg),fill:async(v:string)=>{input.value=v;revoked=true},dispose:async()=>{disposed++}})});
 await expect(fillOwnedDetailsText(one as never,()=>{if(revoked)throw Error("closed")},selector,scope,"old","new",1000,8192,1020)).rejects.toThrow("closed");expect(disposed).toBe(1);dom.window.close();
});
