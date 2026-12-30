import {expect,test} from 'bun:test';
import {readFileSync} from 'node:fs';
import {appSource,files} from './ifc-selected-directrix-overlay.ts';
const source=appSource(readFileSync(files.app,'utf8')),start=source.indexOf('function directrixVisible('),end=source.indexOf('\nlet axisCache',start);if(start<0||end<0)throw Error('directrix fence anchor');
const fn=new Bun.Transpiler({loader:'ts'}).transformSync(source.slice(start,end));
const harness=Function(`const view={},editIdentity={},history={revision:1},source={history},model={source,view,visibility:{hidden:new Set()},isolation:undefined,typePreview:undefined,section:undefined};let directrixOn=true,committedEntity="248",directrixCache={owner:model,source,edit:editIdentity,revision:1,selected:"248",view};const placedPreview=x=>x.view,activeSection=x=>x.section;${fn};return {model,view,source,history,get cache(){return directrixCache},visible:(owner=model,v=view,c=directrixCache)=>directrixVisible(owner,v,c),off:()=>{directrixOn=false},select:()=>{committedEntity="261"},replace:()=>{directrixCache={...directrixCache}}};`);
test('real publication fence rejects retired selection, source, revision and view states',()=>{
 expect(source).toContain('if(input.directrix&&directrixVisible(current,view,input.directrix))');
 let h=harness();expect(h.visible()).toBe(true);h.off();expect(h.visible()).toBe(false);
 h=harness();h.select();expect(h.visible()).toBe(false);h=harness();h.history.revision++;expect(h.visible()).toBe(false);
 h=harness();h.model.source={history:h.history};expect(h.visible()).toBe(false);h=harness();h.model.view={};expect(h.visible()).toBe(false);
 h=harness();h.model.visibility.hidden.add('248');expect(h.visible()).toBe(false);h=harness();h.model.isolation={id:'261'};expect(h.visible()).toBe(false);
 h=harness();h.model.section={};expect(h.visible()).toBe(false);h=harness();h.model.typePreview={};expect(h.visible()).toBe(false);
 h=harness();const old=h.cache;h.replace();expect(h.visible(h.model,h.view,old)).toBe(false);
});
