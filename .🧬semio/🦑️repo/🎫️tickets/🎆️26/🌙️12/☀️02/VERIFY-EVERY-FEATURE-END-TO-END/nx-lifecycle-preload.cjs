const fs=require("node:fs");
const lifecycle=require(process.env.LIFECYCLE_MODULE);
const Original=lifecycle.CompositeLifeCycle;
lifecycle.CompositeLifeCycle=class extends Original{
 constructor(lifecycles){
  const target=lifecycles.some(item=>item.constructor?.name==="TaskResultsLifeCycle");
  if(target)lifecycles=[...lifecycles,{startTasks(tasks){for(const task of tasks)fs.appendFileSync(process.env.LIFECYCLE_LOG,JSON.stringify({kind:"start",task:task.id})+"\n");},endTasks(results){for(const result of results)fs.appendFileSync(process.env.LIFECYCLE_LOG,JSON.stringify({kind:"end",task:result.task.id,status:result.status})+"\n");}}];
  super(lifecycles);
 }
};
