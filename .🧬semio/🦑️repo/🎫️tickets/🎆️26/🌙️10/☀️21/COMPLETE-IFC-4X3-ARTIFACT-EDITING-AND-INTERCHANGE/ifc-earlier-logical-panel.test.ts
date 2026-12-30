import {test,expect} from 'bun:test';
import {JSDOM} from 'jsdom';
import {readFile} from 'node:fs/promises';
import {resolve} from 'node:path';
if(process.env.IFC_EARLIER_LOGICAL_OVERLAY==='1')(await import('./ifc-earlier-logical-overlay.ts')).register();
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype'),{createEarlierPropertyPanel}=await import(resolve(root,'earlier-property-panel.ts'));
const tick=()=>new Promise<void>(r=>setTimeout(r,0));
test('logical three-state proof, draft and Boolean two-state option',async()=>{
 const dom=new JSDOM(await readFile(resolve(root,'index.html'),'utf8')),doc=dom.window.document;
 try{const rows=['IFCLOGICAL','IFCBOOLEAN'].map((type,i)=>({ownership:{kind:'occurrence',relation:3n},set:2n,property:BigInt(i+1),setName:'P',name:type,value:{kind:'scalar',type,value:i?'T':'U'},editable:false})),edits:any[]=[];
 const port={readProperties(product:bigint,requestId:string){return Promise.resolve({kind:'properties',product,requestId,revision:'r',rows,truncated:false});},checkPrivateScalar(revision:string,tuple:any,requestId:string,type:string){return Promise.resolve({kind:'property-scalar-eligibility',revision,requestId,...tuple,value:type==='IFCLOGICAL'?{kind:'logical',value:'U'}:{kind:'boolean',value:true},eligible:true});},editPrivateScalarAtRevision(revision:string,edit:any){edits.push(edit);return Promise.resolve({kind:'property-scalar',id:edit.property,...edit,slot:2});}};
 const panel=createEarlierPropertyPanel(doc,()=>port,()=>{},4096,true,({commit}:any)=>commit(),()=>{}),owner={model:{},session:{},selection:{},product:30n};panel.update(owner,'en',false);panel.inspect();await tick();
 const field=doc.getElementById('property-boolean') as HTMLSelectElement,unknown=doc.getElementById('property-unknown') as HTMLOptionElement,check=doc.getElementById('earlier-property-check') as HTMLButtonElement,selector=doc.getElementById('property-selector') as HTMLSelectElement;
 expect(field.value).toBe('U');expect(unknown.hidden).toBe(false);expect(unknown.disabled).toBe(false);check.click();await tick();expect(field.disabled).toBe(false);
 field.value='T';field.dispatchEvent(new dom.window.Event('change',{bubbles:true}));panel.update(owner,'de',false);expect(field.value).toBe('T');
 (doc.getElementById('property-form') as HTMLFormElement).dispatchEvent(new dom.window.Event('submit',{bubbles:true,cancelable:true}));await tick();expect(edits[0].value).toEqual({kind:'logical',value:'T'});
 panel.inspect();await tick();selector.selectedIndex=1;selector.dispatchEvent(new dom.window.Event('change',{bubbles:true}));expect(unknown.hidden).toBe(true);expect(unknown.disabled).toBe(true);check.click();await tick();expect(field.value).toBe('T');expect(field.disabled).toBe(false);panel.dispose();
 }finally{dom.window.close();}
});
