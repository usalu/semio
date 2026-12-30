import React from "react";
import { createRoot } from "react-dom/client";
import { InkCanvasHost } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🟦️.tsx";
import fixture from "./🧫️table-scroll.json";
import focusFixture from "./🧫️viewer-focus-browser.json";
import { uiI18nInstance } from "@semio-tech/ui-react/i18n";


const options = new URLSearchParams(location.search);
const mode = options.get("mode") ?? "locked";
const language = options.get("lang");
if (language === "en" || language === "de") await uiI18nInstance.changeLanguage(language);
const zoom = Number(options.get("zoom") ?? "1");
const actions: unknown[] = [];
(globalThis as any).fixtureActions = actions;
const table = { ...fixture.table, locked: mode === "locked" };
const sampleRate = 8000, frames = 4000, wave = new Uint8Array(44 + frames * 2), view = new DataView(wave.buffer);
for (const [at, text] of [[0,"RIFF"],[8,"WAVE"],[12,"fmt "],[36,"data"]] as const) for (let i=0;i<text.length;i++) wave[at+i] = text.charCodeAt(i);
view.setUint32(4, 36 + frames * 2, true); view.setUint32(16, 16, true); view.setUint16(20, 1, true); view.setUint16(22, 1, true); view.setUint32(24, sampleRate, true); view.setUint32(28, sampleRate * 2, true); view.setUint16(32, 2, true); view.setUint16(34, 16, true); view.setUint32(40, frames * 2, true);
const media = { id:"media", name:"Media", kind:"widget", widget:"fixture", state:"{}", x:250, y:10, width:300, height:350, visible:true, locked:false, preview:{key:"stack",type:"box",direction:"column",children:[{key:"audio",type:"media",assetKey:"audio",media:"audio",label:"Audio: track"},{key:"video",type:"media",assetKey:"video",media:"video",label:"Video: preview"},{key:"download",type:"download",assetKey:"attachment",filename:"board-data.bin",label:"Download attachment"},{key:"caption",type:"field",value:"old",size:12,region:"caption",label:"Caption"}]} };
const data = btoa(String.fromCharCode(...wave));
const videoData: string = (globalThis as any).fixtureAssetData ?? "";
const focusing = mode === "focus" || mode === "focus-media";
const first = mode === "focus-media" ? { ...media, id:focusFixture.blocks[0].id, name:focusFixture.blocks[0].name, x:focusFixture.blocks[0].x, y:70, preview:{ ...media.preview, children:[media.preview.children[2],media.preview.children[0],media.preview.children[1],media.preview.children[3]] } } : focusFixture.blocks[0];
const document = { schema:"ink.document", id:"browser-fixture", camera:{x:focusing ? -1 : 0,y:0,zoom}, blocks:focusing ? [first,focusFixture.blocks[1]] : [table,media], assets:{audio:{mime:"audio/wav",data}, video:{mime:"video/mp4",data:videoData}, attachment:{mime:"application/octet-stream",data:"data:application/octet-stream;base64,AAEC/w=="}} };
const node = {type:"componentScene",surfaceId:"surface",controllerId:"controller",componentKind:"ink-canvas",inkCanvas:{documentJson:JSON.stringify(document),selectionJson:"[]",activeUtility:"selectDirect",viewMode:"composite",interactive:mode!=="readonly" && !focusing,interactionDomain:{id:"domain",granularityId:"item"}}};
const host = createRoot(documentElement());
const render = () => host.render(React.createElement(InkCanvasHost,{node,onAction:(action:unknown)=>actions.push(action)} as any));
(globalThis as any).fixtureRerender = render;
render();
function documentElement(){return globalThis.document.getElementById("root")!}
