import React,{useState} from 'react';
import { createRoot } from 'react-dom/client';
import { InkTableCellEditorOverlay } from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🗣️ink-editors/🟦️.tsx';
import { uiI18nInstance } from '@semio-tech/ui-react/i18n';
await uiI18nInstance.changeLanguage('en');
const block={kind:'table',id:'table',name:'Table',x:0,y:0,width:200,height:100,rotation:0,visible:true,locked:false,columns:['A','B'],rows:[[{content:'a'},{content:'b'}],[{content:'c'},{content:'d'}]]};
const mode=new URLSearchParams(location.search).get('mode');const at=mode==='first'?{row:-1,col:0}:mode==='last'?{row:1,col:1}:{row:0,col:0};(globalThis as any).tableCommits=[];
function App(){const [open,setOpen]=useState(true);return React.createElement(React.Fragment,null,React.createElement('button',{id:'before'},'Before'),open&&React.createElement(InkTableCellEditorOverlay,{block,at,camera:{x:0,y:0,zoom:1},cellBox:null,onDraft:()=>{},onRelease:()=>{},onCancel:()=>{},onCommit:(value:string,next:unknown)=>{(globalThis as any).tableCommits.push({value,next});setOpen(false)}} as any),React.createElement('button',{id:'after'},'After'))};createRoot(document.getElementById('root')!).render(React.createElement(App));
