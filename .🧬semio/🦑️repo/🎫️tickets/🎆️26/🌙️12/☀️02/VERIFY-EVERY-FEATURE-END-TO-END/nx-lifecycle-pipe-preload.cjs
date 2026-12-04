const fs=require("node:fs"),{createSender}=require("./nx-lifecycle-sender.cjs"),lifecycle=require(process.env.LIFECYCLE_MODULE),Original=lifecycle.CompositeLifeCycle;
const stream=fs.createWriteStream(null,{fd:3,autoClose:true}),sender=createSender(stream,process.env.LIFECYCLE_INVOCATION,16384,250);
lifecycle.CompositeLifeCycle=class extends Original{
 constructor(lifecycles){
  if(lifecycles.some(item=>item.constructor?.name==="TaskResultsLifeCycle"))lifecycles=[...lifecycles,{
   startTasks(tasks){for(const task of tasks)sender.emit({kind:"start",task:task.id});},
   endTasks(results){for(const result of results)sender.emit({kind:"end",task:result.task.id,status:result.status});},
   endCommand(){return sender.finish();}
  }];
  super(lifecycles);
 }
};
