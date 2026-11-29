import * as React from "react";
import {createRoot} from "react-dom/client";
import {Panel,Window,singleTreeLeaf} from "@semio-tech/ui-react";
const leaf = (name: string) => singleTreeLeaf({id:name,name,icon:()=>null,tree:{sections:[]}});
const tabs=[{id:"command",name:"Command",icon:()=>null,kind:"branch" as const,children:["Layout","App","Appearance","Language"].map(leaf)}];
function Demo(){const [visible,setVisible]=React.useState(false);return <Panel anchor={location.hash.slice(1).split('/')[0] as 'top-middle' | 'bottom-middle'} visible={visible} onVisibleChange={setVisible} size={Number(location.hash.split('/')[1])} tabs={tabs}/>;}
createRoot(document.querySelector("main")!).render(location.hash.startsWith("#window-search/") ? <Window id="test-window" fill search={{input:{id:"query"}}}><div /></Window> : <Demo/>);