import React from "react";
import {createRoot} from "react-dom/client";
import {DocumentLibraryV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🟦️.tsx";
import fixture from "./🧫️library-scroll-cancel.json";
const rows=Array.from({length:fixture.rows},(_,i)=>({id:String(i),name:`Row ${i}`,schema:"fixture",changedAt:i}));let cancelled=false;
const library={list:async(options?:{deleted?:boolean})=>options?.deleted?[]:rows,subscribe:()=>()=>{},thumbnailHead:async()=>null};
createRoot(document.getElementById("root")!).render(<DocumentLibraryV1 library={library as never} locale={(window as unknown as {libraryLocale:string}).libraryLocale} activeId={null} create={async()=>{}} open={async()=>{}} duplicate={async(_entry,_name,signal)=>new Promise<string>((_,reject)=>{signal.addEventListener("abort",()=>{cancelled=true;reject(signal.reason)},{once:true})})}/>);
Object.assign(window,{libraryFixture:{cancelled:()=>cancelled}});
