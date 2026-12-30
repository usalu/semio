export function run(events){
 let generation=0;const mount=new Map(),selected=new Map(),captured=new Map(),results=[];
 for(const [kind,instance,value,mode] of events){
  if(['commit','undo','redo','remote'].includes(kind))generation++;
  if(kind==='reconnect')mount.set(instance,(mount.get(instance)??0)+1);
  if(kind==='pick')selected.set(instance,{page:value,generation,mount:mount.get(instance)??0});
  if(kind==='capture')captured.set(instance,selected.get(instance));
  if(kind==='observe'){
   const root=mode==='capture'?captured.get(instance):selected.get(instance);
   results.push(root&&root===selected.get(instance)&&root.generation===generation&&root.mount===(mount.get(instance)??0)?root.page:null);
  }
 }
 return results;
}
