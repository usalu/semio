import React, { useState } from "react";
import { createRoot } from "react-dom/client";
import { NavbarExampleSelect } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🧪️NavbarExampleSelect/🟦️.tsx";
import { UiI18nProvider } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/📚️I18n/⚛️context/🟦️.ts";
import { createShellI18nInstance } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🟦️.ts";
import { SupersedeGateV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts";
import { SupersedeDialogV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.tsx";
const gate = new SupersedeGateV1();
gate.connect({ capture: () => ({ name: "Unsaved drawing", alive: () => true, current: () => true, atRisk: async () => true, save: async () => "saved" }) });
Object.assign(window, { exampleGate: gate });
const german = (window as any).exampleGerman === true;
const instance = createShellI18nInstance(german ? "de" : "en");
function App() { const [value,setValue] = useState("demo"); return <UiI18nProvider instance={instance}><NavbarExampleSelect id="fixture" value={value} includeNoExample={german} options={german ? [{id:"demo",label:"Demo",icon:"file"},{id:"session",label:"Demo-Sitzung",icon:"file"},{id:"orbit",label:"Synthetischer Orbit",icon:"file"}] : [{id:"demo",label:"Demo",icon:"file"},{id:"orbit",label:"Orbit",icon:"file"}]} onValueChange={setValue}/><button id="after">After</button><SupersedeDialogV1 gate={gate} locale="en"/></UiI18nProvider>; }
createRoot(document.getElementById("root")!).render(<App/>);
