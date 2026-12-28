const setup=require("node:fs").readFileSync(require("node:path").join(__dirname,"controls-check.cjs"),"utf8").split("const {med,ic")[0];
Function("require",setup+"("+check.toString()+")()")(require);
function check(){
const files={"bt": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🗂️cluster-level/🧪️tests/🟦️.test.tsx", "bf": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🗂️cluster-level/🧫️fixtures/🔣️.json", "ht": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/❔️shortcut-help/🧪️tests/🟦️.test.tsx", "hf": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/❔️shortcut-help/🧫️fixtures/🔣️.json", "gt": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/⌨️flow-keys/🧪️tests/🟦️.test.tsx", "gf": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/⌨️flow-keys/🧫️fixtures/🔣️.json", "core": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🧰️graph-core/🟦️.ts", "ann": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🗒️annotations/🖱️layer/🟦️.tsx", "inp": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/🟦️.ts", "bar": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🗂️cluster-level/🧭️path-bar/🟦️.tsx", "help": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/❔️shortcut-help/🟦️.tsx", "main": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🟦️.tsx", "key": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/⌨️keymap/🟦️.ts", "short": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/❔️shortcut-help/🔣️.json"};
const read=k=>fs.readFileSync(files[k],"utf8");
const fixture=k=>JSON.parse(read(k));
const h=React.createElement;
const ui=process.env.ui;
const fold=load(ui+"/🧱️elements/↕️Collapsible/🟦️.tsx",{
  "../../🔨️modules/🏷️class-name-composition/🟦️.ts":load(ui+"/🔨️modules/🏷️class-name-composition/🟦️.ts",{}),
  "../../🔨️modules/🏷️class-name-composition/🪆️slot/🟦️.tsx":{},
  "../../🔨️modules/🖱️interaction-presentation/🟦️.ts":{}
});
const ports={"@semio-tech/ui-react":{...rows,...fold},"../../../⚛️react-port/🟦️.ts":React,"../../⚛️react-port/🟦️.ts":React,"../../⌨️editor-input/🟦️.ts":load(files.inp,{}),"../⌨️keymap/🟦️.ts":load(files.key,{}),"@semio-tech/framework":{},"../../🗒️annotations/🟦️.ts":{},"../../🎥️camera/🟦️.ts":{},"../📞️functions/🟦️.ts":{},"../🟦️.ts":{}};
const {handleGraphKeyboard}=load(files.core,ports,'import {graphKeyIntent} from "../⌨️keymap/🟦️.ts"; import {editorCanvasOwnsKey} from "../../⌨️editor-input/🟦️.ts";'+read("core").split("//#region Keyboard")[1].split("//#endregion Keyboard")[0]);
const errors=[];
const verify=(got,expected,name)=>{if(JSON.stringify(got)!==JSON.stringify(expected))errors.push([name,got,expected])};
for(const c of fixture("gf").origins){
 const view=render(h("div",{onKeyDown:e=>handleGraphKeyboard(e,true,{},null,{intent:()=>true})},h("span",{role:c.origin==="canvas"?undefined:c.origin})));
 verify(!fireEvent.keyDown(view.container.querySelector("span"),{key:"+",isComposing:c.composing}),c.zoom,c.origin);
 view.unmount();
}
const {ClusterPathBar}=load(files.bar,ports);
const labels=Function("return "+read("bt").split("const labels = ")[1].split(";")[0])();
for(const c of fixture("bf").portKeys){
 const changes=[],heard=[];
 const levels={crumbs:[{id:"c",name:"Scale"}],show:()=>{},pick:{item:0,round:0},page:null,showPick:()=>{},cancel:()=>{},ports:{inputs:["a","b"].map(id=>({id,name:id,list:false})),outputs:[]},changePort:x=>changes.push(x)};
 const mount=()=>h("div",{onKeyDown:e=>heard.push(e.key)},h(ClusterPathBar,{levels,labels,editable:true}));
 const view=render(mount());
 const trigger=view.getByRole("button",{name:"Ports"});
 fireEvent.click(trigger);
 const field=view.getByRole("textbox",{name:"Name: a"});
 fireEvent.change(field,{target:{value:"Sum"}});
 fireEvent.keyDown(field,{key:c.key,altKey:c.key==="ArrowDown",isComposing:c.composing});
 if(c.key==="Enter"&&!c.composing){view.rerender(mount());fireEvent.blur(field)}
 verify(changes,c.changes,c.key);
 fireEvent.keyDown(trigger,{key:"Escape"});
 verify([trigger.getAttribute("aria-expanded"),document.activeElement===trigger,heard],["false",true,[]],"close");
 levels.crumbs=[{id:"other",name:"other"}];
 view.rerender(mount());
 verify(view.queryAllByRole("textbox").length,0,"new level");
 view.unmount();
}
const part=({children})=>h("div",null,children);
Object.assign(ports["@semio-tech/ui-react"],{Dialog:({open,children})=>open?children:null,DialogContent:part,DialogDescription:part,DialogHeader:part,DialogTitle:part});
const {GraphShortcutHelp}=load(files.help,{...ports,"@semio-tech/ui/modules/keybinding-text-interpretation":{keybindingPlatformUsesMetaV1:()=>false},"./🔣️.json":{default:fixture("short")},"../🧩️extension-texts/🟦️.ts":{catalogueText:(x,lang)=>x[lang]}});
for(const c of fixture("hf").sections){
 const view=render(h(GraphShortcutHelp,{open:true,onOpenChange:()=>{},language:c.language}));
 const button=view.container.querySelector("h3 button");
 verify(!!button,true,"foldable");
 if(button){
  verify(button.getAttribute("aria-expanded"),String(c.initial),"expanded");
  fireEvent.click(button);
  verify(document.getElementById(button.getAttribute("aria-controls")).hidden,!c.toggled,"collapsed");
 }
 view.unmount();
}
const cf=JSON.parse(fs.readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🔌️keyboard-connection/🧪️tests/🔣️.json"));
const {FlowKeyboardConnection}=load("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🔌️keyboard-connection/🟦️.tsx",{...ports,"../🧰️graph-core/🟦️.ts":{}});
const catalogue=load("🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🤝️collaboration/🟦️.ts",{});
for(const [locale,expected] of Object.entries(cf.selected)){
 const count=(locale==="en"?catalogue.collaborationEn:catalogue.collaborationDe).presence.selected;
 verify(count?.label.normal.replace("{{count}}","3"),expected,locale);
}
for(const c of cf.dismiss){
 const view=render(h(FlowKeyboardConnection,{nodes:[],edges:[],labels:{open:"Open",choose:"choose",cancel:"cancel"},dispatch:()=>{throw Error("write")}}));
 const trigger=view.getByTestId("flow-connect-open");
 fireEvent.click(trigger);
 const field=view.getByTestId("flow-connect-source-node");
 fireEvent.keyDown(field,{key:"Escape",isComposing:c.composing});
 verify(trigger.getAttribute("aria-expanded"),String(c.open),"connect dismiss");
 verify(document.activeElement===(c.open?field:trigger),true,"connect focus");
 view.unmount();
}
const labelsPath="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📣️replay-refusal";
const labelsPort=load(labelsPath+"/🟦️.ts",{"./🔣️.json":{default:JSON.parse(fs.readFileSync(labelsPath+"/🔣️.json"))}});
const scope=load("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⌨️window-scope/🟦️.ts",{"@semio-tech/ui-layout":{},"../📣️replay-refusal/🟦️.ts":labelsPort});
const hints=JSON.parse(fs.readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️window-scope/🔣️.json")).unownedHint;
for(const row of hints){
 const locale=new Intl.Locale(row.locale.replaceAll("_","-")).language;
 const expected=scope.KEYBINDING_UNOWNED_LABEL[locale]??Object.values(scope.KEYBINDING_UNOWNED_LABEL).join(" | ");
 assert.equal(row.text,row.chord+" · "+row.label+" — "+expected);
 assert.equal(scope.keybindingUnownedTextV1(row.locale,row.chord,row.label),row.text);
}
console.log("Passed window scope hint locales",hints.length);
const lastFile="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🖼️last-picture/🟦️.tsx";
const last=fs.readFileSync(lastFile,"utf8");
const {lastPictureKeyPassesV1}=load(lastFile,{},last.slice(last.indexOf("const CAMERA_KEYS"),last.indexOf("const PictureWindow")));
const lastKeys=JSON.parse(fs.readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧫️fixtures/🖼️last-picture.json")).keys;
for(const c of lastKeys){
 const event=new KeyboardEvent("keydown",{key:c.key,metaKey:c.meta,isComposing:c.composing,cancelable:true});
 if(c.handled)event.preventDefault();
 verify(lastPictureKeyPassesV1(event,{field:c.target==="field",control:c.target==="control",window:c.target==="window"}),c.passes,c.key);
}
console.log("Checked last picture keys",lastKeys.length);
if(errors.length)throw Error(JSON.stringify(errors.slice(0,12)));
console.log("Graph key origins, port commands, disclosure focus and localized shortcut groups passed");
}
