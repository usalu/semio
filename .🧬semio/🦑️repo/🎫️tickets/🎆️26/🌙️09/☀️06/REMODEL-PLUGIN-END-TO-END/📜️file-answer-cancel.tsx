import React from "react";import {createRoot} from "react-dom/client";
import {FileAnswerField} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/📎️file-answer/🟦️.tsx";
import {UiI18nProvider} from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/📚️I18n/⚛️context/🟦️.ts";
import {createShellI18nInstance} from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🟦️.ts";
const instance=createShellI18nInstance((window as any).fileLocale);let pending:((value:boolean)=>void)|undefined;let calls=0;
createRoot(document.getElementById("root")!).render(<UiI18nProvider instance={instance}><FileAnswerField id="file" value="" disabled={false} label="File" send={()=>{calls++;return new Promise(resolve=>{pending=resolve})}}/></UiI18nProvider>);
Object.assign(window,{fileFixture:{calls:()=>calls,finish:(ok:boolean)=>pending?.(ok)}});
