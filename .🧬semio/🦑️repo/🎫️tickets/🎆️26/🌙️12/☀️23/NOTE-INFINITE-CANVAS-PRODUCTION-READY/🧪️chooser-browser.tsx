import React from "react";
import { createRoot } from "react-dom/client";
import { InkCanvasHost } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🟦️.tsx";
import { uiI18nInstance } from "@semio-tech/ui-react/i18n";
await uiI18nInstance.changeLanguage("en");
const doc = { schema:"ink.document", id:"chooser-browser", camera:{x:0,y:0,zoom:1}, blocks:[], snapEnabled:false, insertables:[{id:"text",label:"Text",icon:"type",category:"basic",categoryLabel:"Basic"}] };
(globalThis as any).chooserActions = [];
const node = {type:"componentScene",surfaceId:"surface",controllerId:"controller",componentKind:"ink-canvas",inkCanvas:{documentJson:JSON.stringify(doc),selectionJson:"[]",activeUtility:"selectDirect",viewMode:"composite",interactive:true,interactionDomain:{id:"chooser-domain",granularityId:"block"}}};
createRoot(document.getElementById("root")!).render(React.createElement(InkCanvasHost,{node,onAction:(action:any)=>(globalThis as any).chooserActions.push(action)} as any));
