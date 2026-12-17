import schema from "../../../../../../🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json" with {type:"json"};

/** 🎟️ Recognizes the exact issued live MCP command and its selected launch. */
export function isMcpDarwinBirthCallerV1(original:Readonly<{arguments:readonly string[];selection:readonly string[];launches:readonly (readonly string[])[]}>,root:string,originalRoot:string):boolean{
 const args=original.arguments,request=JSON.stringify(args),protocol=schema.$defs.Protocol.const;
 return root===originalRoot&&args[0]==="repo"&&protocol.prefix.every((word,index)=>args[index+1]===word)&&!args.some(word=>protocol.helpFlags.includes(word))&&JSON.stringify(original.selection)===request&&original.launches.some(launch=>JSON.stringify(launch)===request);
}
