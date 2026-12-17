import schema from "../../🧬️schema/🔣️.json" with {type:"json"};

/** 💬️ One operator message with its placeholders filled. */
export function laneMessageV1(kind:keyof typeof schema.definitions.Messages.const,parameters:Readonly<Record<string,string|number>>,language:"en"|"de"):string{
 return schema.definitions.Messages.const[kind][language].replace(/\{(\w+)\}/gu,(_,name:string)=>String(parameters[name]??""));
}
