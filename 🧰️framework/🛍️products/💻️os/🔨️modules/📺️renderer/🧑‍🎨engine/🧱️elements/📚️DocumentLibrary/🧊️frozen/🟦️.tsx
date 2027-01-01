import { useLayoutEffect, useRef } from "../../⚛️react-port/🟦️.ts";
import { documentLibraryTextV1 } from "../🟦️.tsx";

type Handover = "giving" | "lost";

/** 🧊️ Blocks editor interaction while leaving the shell's recovery controls operable. */
export function FrozenDocumentV1({locale,handover}:Readonly<{locale:string;handover:Handover}>) {
  const cover=useRef<HTMLDivElement>(null);
  useLayoutEffect(()=>{
    const alert=cover.current;
    const container=alert?.parentElement;
    if(!alert||!container)return;
    const shell=alert.closest("[data-shell-id]")??container;
    const previous=alert.ownerDocument.activeElement;
    const siblings=[...container.children].filter((element):element is HTMLElement=>
      element!==alert && element instanceof HTMLElement && !element.inert);
    for(const element of siblings)element.inert=true;
    const key=(event:Event)=>{
      if(!(event instanceof KeyboardEvent)||event.key==="Tab")return;
      const button=event.target instanceof Element?event.target.closest('button[data-shared-border-cell]'):null;
      const recovery=handover==="lost"&&button?.closest('[data-semio-save-state="lost"]');
      const plain=!event.altKey&&!event.ctrlKey&&!event.metaKey&&!event.shiftKey&&!event.isComposing;
      if(recovery&&plain&&(event.key==="Enter"||event.key===" "))return;
      event.preventDefault();
      event.stopImmediatePropagation();
    };
    shell.addEventListener("keydown",key,true);
    alert.focus({preventScroll:true});
    return ()=>{
      shell.removeEventListener("keydown",key,true);
      for(const element of siblings)element.inert=false;
      if(previous instanceof HTMLElement&&previous.isConnected)previous.focus({preventScroll:true});
    };
  },[handover]);
  return <div ref={cover} role="alert" tabIndex={-1} className="absolute inset-0 z-30 grid place-items-center bg-background/80 px-double text-center">
    <p>{documentLibraryTextV1(locale,handover==="giving"?"handingOver":"lost")}</p>
  </div>;
}
