import React, { useState } from "react";
import { createRoot } from "react-dom/client";
import { flushSync } from "react-dom";
import { uiI18nInstance } from "@semio-tech/ui-react/i18n";
import { InkCanvasHost } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🟦️.tsx";
import { LocalDocumentOwnerContext, LocalDocumentOwnerRegistryV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖋️ink-canvas-surface/🔐️table-draft-lease.json";
await uiI18nInstance.changeLanguage("en");
const registry = new LocalDocumentOwnerRegistryV1();
const owner = registry.acquire({pluginId:"note",appId:"editor",sessionInstanceId:1,runtimeKey:"browser-lease",clientInstanceId:"browser-lease"});
registry.setRecoveryDocumentId(owner,fixture.document);
const key = "semio.text-draft.v1:"+JSON.stringify([fixture.document,JSON.stringify(["ink-table","note","editor",fixture.scene,fixture.block,0,0])]);
sessionStorage.removeItem(key);
(globalThis as any).checkpoint=()=>JSON.parse(sessionStorage.getItem(key) ?? "null");
(globalThis as any).actions=[];
function App(){
 const [value,setValue]=useState(fixture.base);
 (globalThis as any).projectRemote=()=>flushSync(()=>setValue(fixture.remote));
 const block={id:fixture.block,interactionId:fixture.block,name:"Table",x:40,y:80,width:240,height:100,rotation:0,kind:"table",locked:false,visible:true,columns:["Column"],rows:[[{content:value}]]};
 const doc={schema:"ink.document",id:fixture.scene,camera:{x:1,y:1,zoom:1},blocks:[block],snapEnabled:false};
 const node=(surface:string)=>({type:"componentScene",surfaceId:surface,controllerId:"controller",componentKind:"ink-canvas",inkCanvas:{documentJson:JSON.stringify(doc),selectionJson:JSON.stringify([fixture.block]),activeUtility:"selectDirect",viewMode:"composite",interactive:true,interactionDomain:{id:"blocks",granularityId:"block"}}});
 return <LocalDocumentOwnerContext.Provider value={owner}>{["first","second"].map(id=><div className="view" data-test-view={id} key={id}><InkCanvasHost node={node(id) as any} onAction={(action:any)=>(globalThis as any).actions.push({view:id,action})} /></div>)}</LocalDocumentOwnerContext.Provider>;
}
createRoot(document.getElementById("root")!).render(<App/>);
