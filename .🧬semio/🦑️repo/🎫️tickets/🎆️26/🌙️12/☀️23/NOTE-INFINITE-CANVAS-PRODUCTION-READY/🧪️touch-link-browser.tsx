import React,{useState} from 'react';
import { createRoot } from 'react-dom/client';
import { InkCanvasHost } from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🟦️.tsx';
import { uiI18nInstance } from '@semio-tech/ui-react/i18n';
await uiI18nInstance.changeLanguage(new URLSearchParams(location.search).get('lang')==='de'?'de':'en');
const blocks=[{id:'one',interactionId:'one',name:'one',kind:'text',x:10,y:80,width:200,height:70,rotation:0,visible:true,locked:false,fontSize:14,fontWeight:'normal',align:'left',paragraphs:[{runs:[{text:'Open link',link:'https://example.test/first'}]}]}];
const doc={schema:'ink.document',id:'touch-browser',camera:{x:1,y:1,zoom:1},blocks,snapEnabled:false};
(globalThis as any).touchActions=[];
function App(){const [selected,setSelected]=useState<string[]>([]);(globalThis as any).fixtureSelection=selected;const node={type:'componentScene',surfaceId:'surface',controllerId:'controller',componentKind:'ink-canvas',inkCanvas:{documentJson:JSON.stringify(doc),selectionJson:JSON.stringify(selected),activeUtility:'selectDirect',viewMode:'composite',interactive:new URLSearchParams(location.search).get('mode')!=='reader',interactionDomain:{id:'touch-domain',granularityId:'block'}}};return React.createElement(InkCanvasHost,{node,onAction:(a:any)=>{(globalThis as any).touchActions.push(a);if(a.action!=='interactionSelect')return;const ids=JSON.parse(a.args.targets).map((x:any)=>x.id);setSelected(old=>a.args.merge==='replace'?ids:a.args.merge==='additive'?[...new Set([...old,...ids])]:a.args.merge==='invertive'?old.filter(id=>!ids.includes(id)):old)}} as any)}
createRoot(document.getElementById('root')!).render(React.createElement(App));
