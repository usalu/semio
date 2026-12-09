import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import {isDeepStrictEqual} from "node:util";

const root="/Users/ueli/.lv/o/3f08/c/c04c0ce37d9c",framework=join(root,"🧰️framework/🔨️modules"),load=(path:string)=>import(pathToFileURL(join(framework,path)).href);
const [{createBrowserActorAppCommandRequestV1},{decodeAppCommand},{decodePackValue},{createShardCommandIngressPages}]=await Promise.all([load("🌐️browser-bundle/🎯️action-handoff/🎛️command/🟦️.ts"),load("🧾️app-channel/🎛️command-codec/🟦️.ts"),load("🎁️packs/🟦️.ts"),load("🎭️actor/📮️shard-client/📜️wire/🟦️.ts")]);
const shell=join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements"),loadShell=(path:string)=>import(pathToFileURL(join(shell,path)).href);
const [{buildActiveExampleAction},{withDeclaredCommandAddressV1},{windowActionInvocation}]=await Promise.all([loadShell("🛠️ShellHelpers/🔩️plumbing/🔀️example-switching/🟦️.ts"),loadShell("🏛️ShellHost/📨️program-invocation/🟦️.ts"),loadShell("🏛️ShellHost/📨️window-invocation/🟦️.ts")]);
const descriptor=JSON.parse(await readFile(join(root,"🌎️hub/🧩️compositions/🏙️bim/🧩️component/🔣️.json"),"utf8"));
const house=descriptor.manifest.examples.find((row:any)=>row.id==="house");if(descriptor.manifest.pluginId!=="bim"||typeof house?.artifactJson!=="string"||!house.artifactJson.startsWith("semio bim.model.dsl v1"))throw Error("Exact registered House DSL required");
const editor=descriptor.manifest.apps.find((row:any)=>row.id==="s.bim.model@1/*#editor"),viewer=descriptor.manifest.apps.find((row:any)=>row.id==="s.bim.model@1/*#viewer");
if(!editor?.commands.some((row:any)=>row.id==="exportModel")||!viewer?.commands.some((row:any)=>row.id==="setActiveExample"))throw Error("Declared c04 actions required");
const owner={scope:{spaceId:"fixture-space",documentId:"fixture-document"},verifiedSurfaceId:editor.id,appChannelVersion:25,activationGeneration:"1",instanceId:1,surfaceRevision:1,actionSequence:1},view={activeModeId:"edit",activeWindowKindId:"bim-edit-world",windowId:"bim-edit-world"},session={pluginId:"bim",app:editor,viewState:view};
for(const [index,row] of [{action:"setActiveExample",args:{exampleId:"house"}},{action:"exportModel",args:{format:"gbxml"}}].entries()){
 const action=row.action==="setActiveExample"?buildActiveExampleAction(editor.controllerId,"house"):{controllerId:editor.controllerId,action:row.action,args:row.args},addressed=withDeclaredCommandAddressV1(action,{pluginId:"bim",app:editor,activeModeId:"edit"});
 if((row.action==="exportModel")!==Boolean(addressed.commandAddress))throw Error("Declared editor routing differs");
 const invocation=addressed.commandAddress?{address:addressed.commandAddress,arguments:addressed.args}:windowActionInvocation(session,addressed,[],view.windowId),request=createBrowserActorAppCommandRequestV1({...owner,actionSequence:index+1},invocation,view);
 if(request.payload.kind!=="app-command")throw Error("App command required");
 const bytes=Uint8Array.from(request.payload.bytes),decoded=decodeAppCommand(bytes);
 if(!("Command" in decoded))throw Error("Command frame required");
 let offset=1;const natural=()=>{let value=0,multiplier=1,byte=0;do{if(offset>=bytes.length)throw Error("Truncated frame");byte=bytes[offset++];value+=(byte&127)*multiplier;multiplier*=128;}while(byte&128);return value;};const rawSequence=natural(),commandLength=natural(),rawCommand=bytes.subarray(offset,offset+commandLength);offset+=commandLength;const viewLength=natural(),rawView=bytes.subarray(offset,offset+viewLength);offset+=viewLength;if(rawSequence!==index+1||offset!==bytes.length||!isDeepStrictEqual(Array.from(rawCommand),decoded.Command.command)||!isDeepStrictEqual(Array.from(rawView),decoded.Command.view_state))throw Error("Independent AppCommand frame parse differs");
 const value=decodePackValue(Uint8Array.from(decoded.Command.command));if(!isDeepStrictEqual(value,invocation))throw Error("Invocation round trip differs");
 const pages=createShardCommandIngressPages({owner:1n,generation:1n,instance:1,seq:BigInt(index+1),commandIndex:0,commandCount:1,command:bytes});
 if(pages.length!==1||Buffer.compare(Buffer.from(pages[0].bytes),Buffer.from(bytes)))throw Error("Exact command page required");
 console.log(JSON.stringify({action:row.action,app:editor.id,arguments:row.args,route:addressed.commandAddress?"declared-command":"window-action",commandBytes:bytes.length,pages:pages.length,kind:pages[0].cursor.kind,sequence:index+1,authority:"synthetic fixture only"}));
}
