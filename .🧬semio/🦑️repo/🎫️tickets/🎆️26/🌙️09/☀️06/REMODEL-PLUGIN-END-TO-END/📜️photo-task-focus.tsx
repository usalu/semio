import React,{useState} from "react";import {createRoot} from "react-dom/client";
import {TaskManagerTasksPanel,documentTransferTasksV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧵️TaskManager/🟦️.tsx";
import {UiI18nProvider} from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/📚️I18n/⚛️context/🟦️.ts";
import {createShellI18nInstance} from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🟦️.ts";
const fixture=(window as any).taskInput,locale=(window as any).taskLocale,instance=createShellI18nInstance(locale);let calls=0;
function App(){const [cancelled,setCancelled]=useState(false);const tasks=documentTransferTasksV1([{id:"fixture",file:fixture.file,pluginId:"remodel",startedAtMs:Date.now(),progress:{completed:fixture.completed,total:fixture.total,text:`${fixture.completed} / ${fixture.total}`},cancelling:cancelled}]);return <UiI18nProvider instance={instance}><TaskManagerTasksPanel tasks={tasks} controls={{onCancel:()=>{calls++;setCancelled(true)},onSuspend:()=>{},onResume:()=>{}}}/><button id="after">After</button></UiI18nProvider>}
createRoot(document.getElementById("root")!).render(<App/>);Object.assign(window,{taskFixture:{calls:()=>calls}});
