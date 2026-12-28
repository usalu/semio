import {expect,test} from 'bun:test';
import {applyPatch} from 'fast-json-patch';
import cases from './history-inspection-cases.json';
import {IfcEditHistory,type IfcEditInspection} from '../../🧬️schema/🧬️mutations/🟦️.ts';
import type {IfcApplyOptions} from '../../🧬️schema/🔺️diff/🟦️.ts';
import type {IfcSnapshot} from '../../🧬️schema/📸️snapshot/🟦️.ts';

const graph=():IfcSnapshot=>({schema:'stdio.ifc',header:{fileDescription:[],fileName:[],fileSchema:[{kind:'aggregate',value:[{kind:'string',value:'IFC4X3_ADD2'}]}]},entities:[{id:1n,name:'IFCWALL',args:[{kind:'string',value:'Original'}],complex:[]}]});
const change=(value:string)=>({mutation:'setEntityArg' as const,id:1n,index:0,value:{kind:'string' as const,value}});
const wire=(value:unknown)=>JSON.parse(JSON.stringify(value,(_,value)=>typeof value==='bigint'?value.toString():value));
async function setup(kind:string){const history=await IfcEditHistory.create(graph());if(kind!=='mutation')await history.executeAsync(change('Edited'),0);if(kind==='redo')await history.undoAsync(1);return history;}
async function operation(history:IfcEditHistory,kind:string,inspect:IfcEditInspection,options:IfcApplyOptions={}){const rev=history.revision;return kind==='mutation'?history.executeAsync(change('Edited'),rev,options,inspect):kind==='undo'?history.undoAsync(rev,options,inspect):history.redoAsync(rev,options,inspect);}

test('inspection refusal and independently owned views preserve each history lane',async()=>{
 for(const row of cases.cases){
  const history=await setup(row.kind);const before=history.snapshot,events=history.events,revision=history.revision,undo=history.canUndo,redo=history.canRedo;
  await expect(operation(history,row.kind,async()=>{throw new Error('inspection refused')})).rejects.toThrow('inspection refused');
  expect(history.snapshot).toEqual(before);expect(history.events).toEqual(events);expect(history.revision).toBe(revision);expect(history.canUndo).toBe(undo);expect(history.canRedo).toBe(redo);
  let calls=0;const result=await operation(history,row.kind,async(event,snapshot)=>{calls++;expect(String(event.kind)).toBe(row.kind);const proposed=await snapshot();expect(proposed.entities[0]!.args[0]).toEqual({kind:'string',value:row.after});proposed.entities[0]!.args[0]={kind:'string',value:'tampered'};event.diff.entities!.modified![0]!.diff.args!.modified![0]!.value={kind:'string',value:'tampered'};const again=await snapshot();expect(again.entities[0]!.args[0]).toEqual({kind:'string',value:row.after});});
  expect(calls).toBe(1);expect(String(result?.kind)).toBe(row.kind);const oracle=applyPatch(wire(before),[{op:'replace',path:'/entities/0/args/0/value',value:row.after}]).newDocument;expect(wire(history.snapshot)).toEqual(oracle);expect(result!.diff.entities!.modified![0]!.diff.args!.modified![0]!.value).toEqual({kind:'string',value:row.after});
 }
});

test('concurrent publication or cancellation during inspection refuses the pending edit',async()=>{
 for(const row of cases.cases){
  for(const cancelled of [false,true]){
   const history=await setup(row.kind),revision=history.revision,controller=new AbortController();let entered!:()=>void,release!:()=>void;const started=new Promise<void>(resolve=>entered=resolve),gate=new Promise<void>(resolve=>release=resolve);
   const pending=operation(history,row.kind,async()=>{entered();await gate;},{signal:controller.signal});await started;
   if(cancelled)controller.abort();else await history.executeAsync({mutation:'setEntityName',id:1n,name:'IFCSLAB'},revision);
   const after=history.snapshot,events=history.events,committed=history.revision,undo=history.canUndo,redo=history.canRedo;release();await expect(pending).rejects.toThrow(cancelled?/cancelled/:/revision/);
   expect(history.snapshot).toEqual(after);expect(history.events).toEqual(events);expect(history.revision).toBe(committed);expect(history.canUndo).toBe(undo);expect(history.canRedo).toBe(redo);
  }
 }
});

test('empty operations do not invoke inspection',async()=>{const history=await setup('mutation');let inspected=false;const inspect=()=>{inspected=true;};expect(await history.executeAsync(change('Original'),0,{},inspect)).toBeUndefined();expect(await history.undoAsync(0,{},inspect)).toBeUndefined();expect(await history.redoAsync(0,{},inspect)).toBeUndefined();expect(inspected).toBe(false);});
