import React from 'react';
import { createRoot } from 'react-dom/client';
import { InkMathEditorOverlay } from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🗣️ink-editors/🟦️.tsx';
import { uiI18nInstance } from '@semio-tech/ui-react/i18n';
await uiI18nInstance.changeLanguage('en');
const mode=new URLSearchParams(location.search).get('mode');const block={kind:'math',id:'math',name:'Math',x:mode==='fit'?30:innerWidth-30,y:mode==='fit'?40:innerHeight-35,width:20,height:30,rotation:0,visible:true,locked:false,tex:'x^2',displayMode:true};(globalThis as any).mathCommits=[];
createRoot(document.getElementById('root')!).render(React.createElement(InkMathEditorOverlay,{block,camera:{x:0,y:0,zoom:1},viewport:[innerWidth,innerHeight],canvasRef:{current:document.getElementById('root') as HTMLDivElement},insets:{top:0,bottom:0},onCommit:(tex:unknown,displayMode:unknown)=>(globalThis as any).mathCommits.push({tex,displayMode}),onCancel:()=>{}} as any));
