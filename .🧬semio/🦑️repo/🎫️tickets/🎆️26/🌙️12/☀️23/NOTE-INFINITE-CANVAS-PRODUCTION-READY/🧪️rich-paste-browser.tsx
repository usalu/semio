import React from 'react';
import { createRoot } from 'react-dom/client';
import { InkTextEditorOverlay } from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🗣️ink-editors/🟦️.tsx';
import { uiI18nInstance } from '@semio-tech/ui-react/i18n';
await uiI18nInstance.changeLanguage('en');
const block={kind:'text',id:'paste',name:'Paste',x:10,y:100,width:500,height:160,rotation:0,visible:true,locked:false,fontSize:16,fontWeight:'normal',align:'left',paragraphs:[{runs:[{text:'abc'}]}]};
createRoot(document.getElementById('root')!).render(React.createElement(InkTextEditorOverlay,{block,camera:{x:0,y:0,zoom:1},onCommit:(paragraphs:unknown)=>(globalThis as any).pasteCommitted=paragraphs,onCancel:()=>{}} as any));
