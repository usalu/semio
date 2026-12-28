const fs=require("node:fs"),ts=require("typescript"),assert=require("node:assert/strict");
const [command,reg,match,key,cases]=["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔎️command-bar/🔸️command/🟦️.tsx", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎛️command-registry/🟦️.tsx", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🔤️chord-key/🟦️.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔎️command-bar/🧪️tests/commands.json"];
const read=p=>fs.readFileSync(p,"utf8");
const compile=s=>ts.transpileModule(s,{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ESNext}}).outputText;
function methods(p,ids,ports={}){
 const source=ts.createSourceFile(p,read(p),ts.ScriptTarget.Latest,true);
 const code=source.statements.filter(s=>s.name&&ids.includes(s.name.text)).map(s=>s.getText(source)).join(String.fromCharCode(10));
 const api={};
 Function("exports",...Object.keys(ports),compile(code))(api,...Object.values(ports));
 return api;
}
const chord={};
Function("exports",compile(read(key)))(chord);
const helpers={...methods(match,["keyboardEventMatchesChord"],chord),...methods(reg,["commandAddressKey","commandKeybindingChords","detectCommandPlatform","isOsCommandAddress"])};
const raw=read(command);
function make(name,ports){
 const start=raw.indexOf("const "+name+" = useCallback("),end=raw.indexOf("  useShellKeydown",start);
 return Function(...Object.keys(ports),compile(raw.slice(start,end))+";return "+name)(...Object.values(ports));
}
const failures=[];
for(const test of JSON.parse(read(cases))){
 const definition={id:"save",inPalette:true,keybindings:[{chord:test.chord}]};
 const calls=[];
 const entry=owner=>({definition,address:{owner,commandId:"save"}});
 const ports={...helpers,controlOwnsKeyboardEvent:()=>false,actsOncePerPressV1:()=>true,useCallback:f=>f,onCommand:a=>calls.push(typeof a.owner==="string"?a.owner:"plugin"),resolveKeybindingIntent:()=>({kind:"fire"}),expandedCommandIdRef:{},commandStagedArgsByCommandIdRef:{current:{}},mobile:false,LOCAL_DOCUMENT_COMMANDS_V1:{save:{id:"save"}},commitFocusedFieldV1:()=>{},resolvedCommands:[entry({plugin:{pluginId:"p"}}),...(test.reserved?[entry("os")]:[])]};
 make(test.reserved?"handleDocumentKeydown":"handleCommandKeydown",ports)({ctrlKey:true,metaKey:false,shiftKey:false,altKey:false,key:test.key,repeat:test.repeat,isComposing:test.composing,defaultPrevented:test.handled,preventDefault(){},stopPropagation(){}});
 if((calls[0]??null)!==test.expected||calls.length>1)failures.push([test,calls]);
}
console.log("Command keyboard failures",failures);
assert.deepEqual(failures,[]);
