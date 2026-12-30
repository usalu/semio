import assert from "node:assert/strict";
export function withGridContext(source:string):string{
 const anchor="  /** 🗺️ Borrow source-indexed grid owners for one axis. */";
 assert.equal(source.split(anchor).length,2);
 return source.replace(anchor,()=>"  /** 🗺️ Matches a representation context against the single captured project's declared context roster. */\n  async hasProjectContext(id:bigint,control:IfcIoControl):Promise<boolean>{\n    const contexts=this.projects.length===1?this.projects[0]!.args[7]:undefined;\n    if(contexts?.kind!==\"aggregate\")return false;\n    for(const [index,context] of contexts.value.entries()){\n      if(index% (control.batchSize!) ===0)await ifcCheckpoint(control,\"project-contexts\",index,contexts.value.length);\n      if(context.kind===\"reference\"&&context.value===id)return true;\n    }\n    return false;\n  }\n"+anchor);
}
