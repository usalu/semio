import * as React from "react";
import { createRoot } from "react-dom/client";
import { OpenWithPrompt,OpenWithPromptHostV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧭️open-with/🟦️.tsx";
import { ifcPickedFilePreviewOfV1 } from "../../../../../../../✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🏗️ifc/📰️header-preview/🟦️.ts";
import { createShellScope,ShellScopeProvider } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🐚️ShellScope/🟦️.tsx";
import { createMemoryStoragePort } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔨️modules/🗄️storage-port/🟦️.ts";
import "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎨️.css";

import { readPickedFileHeadV1,routePickedFileV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📂️picked-file-opening/🟦️.ts";
import { S_FORMAT_CATALOG_V1 } from "../../../../../../../✏️s/🧑‍💻dev/🚀️entry/🧭️format-catalog/🟦️.ts";

const lang=new URL(location.href).searchParams.get("lang");
if(lang!=="en"&&lang!=="de")throw Error("Fixture requires a locale");
const locale: "en" | "de" = lang;
const mount=document.querySelector<HTMLElement>("#app")!;
const scope=createShellScope({storage:createMemoryStoragePort(),initialLocale:lang,ownsPage:true});
scope.rootRef.current=document.querySelector<HTMLElement>(".semio-scope");
scope.portalLayerRef.current=document.querySelector<HTMLElement>("#portal");
const host=new OpenWithPromptHostV1();
const options=[{id:"bim",label:"BIM"},{id:"ifc",label:"IFC"}];

function Fixture(){
  const [outcome,setOutcome]=React.useState("");
  const input="IFC";
  return (
    <ShellScopeProvider scope={scope}>
      <label>{input}<input type="file" accept=".ifc" onChange={event=>{
        const file=event.currentTarget.files?.[0];
        event.currentTarget.value="";
        if(!file)return;
        setOutcome("");
        const signal=new AbortController().signal;
        let head:Uint8Array|undefined;
        void routePickedFileV1(S_FORMAT_CATALOG_V1,file,async bytes=>{
          head=await readPickedFileHeadV1(file,bytes,signal);
          return head;
        }).then(route=>{
          if(route.kind!=="routed")throw Error("Fixture could not route IFC");
          const provider=ifcPickedFilePreviewOfV1(route.kindId??route.resolution.format.kindId);
          if(!provider)throw Error("Fixture IFC preview provider unavailable");
          return host.request({name:file.name,options,signal,preview:{file,provider,
            ...(head?{retained:{bytes:head,totalBytes:file.size}}:{})}});
        }).then(option=>setOutcome(option??"cancelled"),error=>setOutcome(String(error)));
      }}/></label>
      <output aria-label="Outcome">{outcome}</output>
      <OpenWithPrompt host={host} locale={locale}/>
    </ShellScopeProvider>
  );
}

createRoot(mount).render(<Fixture/>);
