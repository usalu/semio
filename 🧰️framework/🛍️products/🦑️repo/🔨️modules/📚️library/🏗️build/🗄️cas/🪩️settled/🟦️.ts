type Subscribers=Readonly<{members:Set<()=>void>;settled:{value:boolean}}>;
const subscribers=new WeakMap<Promise<unknown>,Subscribers>();

/** 🪩️ Waits for `task` to settle or for `budget` to resolve, whichever comes first, and answers whether the task settled first. Unlike `Promise.race([task,budget])` it hangs one reaction on `task` however many callers wait for it: a caller that gave up leaves nothing behind on a task that stays pending for minutes (a collection of the store, a sweep), where every `Promise.race` of a write that waited for it kept its reaction, its closures and the request they held until the task ended (heap statistic of a replayed server: promises, lexical environments and urls grew with every write and survived the collection of garbage). */
export function casSettledWithinV1(task:Promise<unknown>,budget:Promise<unknown>):Promise<boolean>{
 let known=subscribers.get(task);
 if(known===undefined){
  const created:Subscribers={members:new Set(),settled:{value:false}},wake=():void=>{created.settled.value=true;const woken=[...created.members];created.members.clear();for(const call of woken)call();};
  known=created;subscribers.set(task,created);task.then(wake,wake);
 }
 const joined=known;
 if(joined.settled.value)return Promise.resolve(true);
 return new Promise<boolean>(accept=>{
  const settled=():void=>accept(true);
  joined.members.add(settled);
  void budget.then(()=>{joined.members.delete(settled);accept(false);});
 });
}
