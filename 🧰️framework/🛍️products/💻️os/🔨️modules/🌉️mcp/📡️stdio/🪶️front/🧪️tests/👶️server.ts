/** 👶️ Stands for the native server: answers the handshake, lists no tools, names the model it was started with, reports a missing one and says whether the model folders of its manifest are there. */
import {appendFileSync,existsSync} from "node:fs";
import {createInterface} from "node:readline";
import {createHash} from "node:crypto";

const log=process.env.MCP_FRONT_TEST_LOG,manifest=process.env.SEMIO_MCP_COMPONENT_MODELS??"";
const present=()=>manifest.startsWith("{")&&(JSON.parse(manifest) as{models:{root:string}[]}).models.every(model=>existsSync(model.root));
if(log)appendFileSync(log,JSON.stringify({event:manifest.startsWith("{")&&!present()?"server-without-copies":"server",pid:process.pid,path:process.argv[1],ppid:process.ppid})+"\n");
const answer=(id:unknown,result:unknown)=>process.stdout.write(JSON.stringify({jsonrpc:"2.0",id,result})+"\n");
createInterface({input:process.stdin}).on("line",line=>{
 const frame=JSON.parse(line) as{id?:unknown;method?:string;params?:{name?:string;protocolVersion?:string;arguments?:{text:string}}};
 if(frame.id===undefined||!frame.method)return;
 if(frame.method==="initialize")return answer(frame.id,{protocolVersion:frame.params!.protocolVersion,capabilities:{tools:{listChanged:true}},serverInfo:{name:"fake",version:"0"}});
 if(frame.method==="tools/list")return answer(frame.id,{tools:[{name:"fake",inputSchema:{type:"object"}}]});
 if(frame.method!=="tools/call")return answer(frame.id,{});
 const models=manifest;
 if(frame.params!.name==="echo"){
  if(log)appendFileSync(log,JSON.stringify({event:"echo",pid:process.pid,id:frame.id})+"\n");
  return answer(frame.id,{content:[{type:"text",text:createHash("sha256").update(frame.params!.arguments!.text).digest("hex")}]});
 }
 if(frame.params!.name==="copies")return answer(frame.id,{content:[{type:"text",text:String(present())}]});
 if(frame.params!.name==="model"&&!models.includes("sketch"))return answer(frame.id,{isError:true,content:[{type:"text",text:"PLUGIN_UNAVAILABLE: missing"}],structuredContent:{code:"PLUGIN_UNAVAILABLE",details:{cause:"model-missing",missingModel:{pluginId:"sketch",cratePath:"a/sketch"},summary:{en:"missing",de:"fehlt"}}}});
 answer(frame.id,{content:[{type:"text",text:models}]});
}).on("close",()=>process.exit(0));
