import React from "react";import { createRoot } from "react-dom/client";
import { InkTextEditorOverlay } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🗣️ink-editors/🟦️.tsx";
import { uiI18nInstance } from "@semio-tech/ui-react/i18n";
const localized = new URLSearchParams(location.search).get("locale") === "de";
await uiI18nInstance.changeLanguage(localized ? "de" : "en");
if (localized) document.documentElement.style.fontSize = "12px";
const block={kind:"text",id:"sample",name:"Sample",x:480,y:700,width:120,height:100,rotation:0,visible:true,locked:false,fontSize:16,fontWeight:"normal",align:"left",paragraphs:[{runs:[{text:"example", ...(localized ? { link: "https://example.test/" } : {})}]}]};
const root=document.getElementById("root") as HTMLDivElement;(globalThis as any).commits=[];
createRoot(root).render(React.createElement(InkTextEditorOverlay,{block,camera:{x:0,y:0,zoom:.5},viewport:[innerWidth,innerHeight],canvasRef:{current:root},insets:{top:0,bottom:0},onCommit:(p:unknown)=>(globalThis as any).commits.push(p),onCancel:()=>{}} as any));
