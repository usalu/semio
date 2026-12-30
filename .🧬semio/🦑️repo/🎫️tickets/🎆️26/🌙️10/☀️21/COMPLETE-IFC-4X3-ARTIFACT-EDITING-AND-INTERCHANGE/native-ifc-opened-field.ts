/** 🪟 Expected identity of the actual mounted Details window. */
export type DetailsScope = Readonly<{spaceId:string;documentId:string;instanceId:string;windowId:string}>;
type Inspection = Readonly<{scope:DetailsScope;max:number}>;
type Handle = {evaluate<T>(fn:(node:Element,arg:Inspection)=>T,arg:Inspection):Promise<T>;fill(value:string,options:{timeout:number}):Promise<void>;dispose():Promise<void>};
type Locator = {elementHandle(options:{timeout:number}):Promise<Handle|null>};

/** 🧷 Checks the real input and its nearest mounted editor surface before returning its value. */
export function detailsTextState(node:Element,arg:Inspection):string {
 const view=node.ownerDocument.defaultView;
 if(!view||!((node instanceof view.HTMLInputElement&&node.type==="text")||node instanceof view.HTMLTextAreaElement))throw Error("Details text input required");
 const input=node as HTMLInputElement|HTMLTextAreaElement;
 const key=node.getAttribute("data-ui-node-key")??"", surface=node.closest("[data-surface-role]");
 if(!/^sd-[0-9a-f]{16}-text$/u.test(key)||!node.closest("[role=tree]")||!surface||surface.getAttribute("data-surface-role")!=="editor"||surface.getAttribute("data-surface-window-kind-id")!=="s.stdio.window.snapshot-details"||surface.getAttribute("data-surface-space-id")!==arg.scope.spaceId||surface.getAttribute("data-surface-document-id")!==arg.scope.documentId||surface.getAttribute("data-surface-session-instance-id")!==arg.scope.instanceId||surface.getAttribute("data-surface-window-id")!==arg.scope.windowId||input.disabled||input.readOnly||node.closest("[aria-disabled=true]")||node.closest("[aria-readonly=true]"))throw Error("Details input scope or editability mismatch");
 if(input.value.length>arg.max)throw Error("Details value exceeds observation bound");
 return input.value;
}

/** ✏️ Fills one mounted Details input through its existing page owner. */
export async function fillOwnedDetailsText(one:(selector:string)=>Promise<Locator>,check:()=>void,selector:string,scope:DetailsScope,expected:string,value:string,timeout:number,maxChars:number,maxBytes:number):Promise<void>{
 check();
 if(!selector||selector.length>maxChars||![scope.spaceId,scope.documentId,scope.instanceId,scope.windowId].every(v=>v.trim().length>0&&v.length<=maxChars)||expected.length>maxChars||value.length>maxChars||new TextEncoder().encode(expected).byteLength>maxBytes||new TextEncoder().encode(value).byteLength>maxBytes)throw Error("Details input exceeds bound");
 const locator=await one(selector);check();const node=await locator.elementHandle({timeout});
 if(!node)throw Error("Details input detached");
 try {
  const args={scope,max:maxChars};
  if(await node.evaluate(detailsTextState,args)!==expected)throw Error("Details preimage changed");
  check();await node.fill(value,{timeout});check();
  if(await node.evaluate(detailsTextState,args)!==value)throw Error("Details input changed during fill");
  check();
 } finally {await node.dispose();}
}
