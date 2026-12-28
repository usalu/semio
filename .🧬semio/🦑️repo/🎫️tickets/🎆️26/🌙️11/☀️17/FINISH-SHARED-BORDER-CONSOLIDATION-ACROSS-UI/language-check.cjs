const setup=require("node:fs").readFileSync(require("node:path").join(__dirname,"controls-check.cjs"),"utf8").split("const {med,ic")[0];
Function("require",setup+"("+check.toString()+")()")(require);
async function check(){
const root="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements";
const assert=require("node:assert/strict"),h=React.createElement;
const choices=require(path.resolve(root,"🌐️LanguageSwitch/🔣️.json"));
const ports={"@semio-tech/ui-react":rows,"@semio-tech/framework":{SHELL_LOCALES:Object.keys(choices)},"../⚛️react-port/🟦️.ts":React,"../../⚛️react-port/🟦️.ts":React,"./🔣️.json":{default:choices},"../../🌐️LanguageSwitch/🔣️.json":{default:choices}};
const sw=load(root+"/🌐️LanguageSwitch/🟦️.tsx",ports).ShellLanguageSwitchV1;
const picker=load(root+"/🏛️ShellHost/🌐️locale-picker/🟦️.tsx",ports).ShellLocalePicker;
for(const row of require(path.resolve(root,"🌐️LanguageSwitch/🧪️tests/choices.json"))){
 const events=[];
 const ui=render(h(sw,{...row,onChange:x=>events.push(x)}));
 const select=ui.getByRole("combobox",{name:choices[row.locale].label});
 assert.equal(select.disabled,row.locked);
 assert.equal(select.value,row.locale);
 fireEvent.change(select,{target:{value:row.target}});
 assert.deepEqual(events,row.expected);
 ui.unmount();
}
const clicks=[],ui=render(h(picker,{onChoose:x=>clicks.push(x)}));
for(const [key,value] of Object.entries(choices)){
 const button=ui.getByRole("button",{name:value.name});
 assert(button.closest("[data-shared-border-cells]"));
 fireEvent.click(button);
}
assert.deepEqual(clicks,Object.keys(choices));
ui.unmount();
console.log("Passed initial language choice and locked and editable switches");
}
