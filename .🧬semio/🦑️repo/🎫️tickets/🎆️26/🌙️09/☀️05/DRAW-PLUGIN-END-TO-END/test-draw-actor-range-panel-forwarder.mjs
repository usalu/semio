import {readFileSync} from 'node:fs';import assert from 'node:assert/strict';
const stage='.cache/drhostui/tree/',meta=JSON.parse(readFileSync('.cache/drhostui/stage.json','utf8')),p=Object.keys(meta.bases).find(x=>x.includes('🌳️tree-windows/🟦️.tsx')),t=readFileSync(stage+p,'utf8');
function section(a,b){let i=t.indexOf(a),j=t.indexOf(b,i+1);assert(i>=0&&j>i);return t.slice(i,j)}
const parts=section('function cachedStoreTreePanelConfigV1','/** 🎭️ Whether')+section('export function cachedActorTreePanelConfigV1','/** 🦴 The ONE');
const js=new Bun.Transpiler({loader:'tsx'}).transformSync(parts).replaceAll('export ','');
const fn=new Function('treeWindowOpenSignatureV1','interpretedTreePanelConfigV1','cachedTreePanelConfigV1','pendingPanelUiNodeV1','uiIntentToActionDescriptor','panelActionRoutesThroughHostV1',js+';return cachedActorTreePanelConfigV1')(()=>'',(...args)=>({args}),()=>({pending:true}),()=>({}),x=>x,()=>false);
let store={},cache=new Map(),plain=()=>{},location={surface:'s',bodyKey:'b',treeKey:'t'},seen=[],one=(tab,loc,path,extend)=>{seen.push([tab,loc,path,extend]);return true},two=()=>false,panels={stores:new Map([['tab',store]]),onIntent:plain,onAction:plain};
let a=fn(cache,'tab',panels,'b',null);assert.equal(a.args[6],undefined);assert.equal(fn(cache,'tab',panels,'b',null),a);
panels={...panels,onTreeSelectionIntent:one};let b=fn(cache,'tab',panels,'b',null);assert.notEqual(b,a);assert.equal(b.args[6](location,'anchor',true),true);assert.deepEqual(seen,[['tab',location,'anchor',true]]);assert.equal(fn(cache,'tab',panels,'b',null),b);
let c=fn(cache,'tab',{...panels,onTreeSelectionIntent:two},'b',null);assert.notEqual(c,b);assert.equal(c.args[6](location,'anchor',true),false);console.log(JSON.stringify({passed:1,scope:'actual actor panel forwarder and cache'}));
