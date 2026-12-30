import React from "react";import {createRoot} from "react-dom/client";
import {DocumentSwitchCoverV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️document-switch/🟦️.tsx";
import {createDocumentSwitchesV1,createOpeningStateV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️document-switch/🟦️.ts";
import {registerShellActivityRoot} from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔨️modules/🐚️shell-input/🟦️.ts";
const locale=(window as unknown as {testLocale:string}).testLocale,switches=createDocumentSwitchesV1(),opening=createOpeningStateV1(),root=document.getElementById("root")!;registerShellActivityRoot(root);
let pending:ReturnType<typeof switches.begin>|null=null;
createRoot(root).render(<><button id="editor">Editor</button><DocumentSwitchCoverV1 locale={locale} switches={switches} opening={opening} late={<span data-late>Recovery</span>} /></>);
Object.assign(window,{switchFixture:{begin:(name:string)=>{pending=switches.begin(name);},aborted:()=>pending?.signal.aborted??false,end:()=>pending?.end()}});
