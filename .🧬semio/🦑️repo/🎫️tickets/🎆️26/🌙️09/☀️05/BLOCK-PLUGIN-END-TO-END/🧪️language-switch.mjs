import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";
const { ShellLanguageSwitchV1 } = await import(process.cwd() + "/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️LanguageSwitch/🟦️.tsx");
const fixture = JSON.parse(readFileSync(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/🧪️language-switch.json"));
for (const row of fixture.cases) {
 const selected = [];
 const element = ShellLanguageSwitchV1({locale:row.locale,locked:false,onChange:value=>selected.push(value)});
 assert.equal(element.props.role,"group");
 assert.equal(element.props["aria-label"],row.label);
 const buttons = element.props.children;
 assert.deepEqual(buttons.map(button=>button.props.lang),["en","de"]);
 assert.equal(buttons.filter(button=>button.props["aria-pressed"]).length,1);
 buttons.find(button=>button.props.lang === row.locale).props.onClick();
 assert.deepEqual(selected,[]);
 buttons.find(button=>button.props.lang === row.other).props.onClick();
 assert.deepEqual(selected,[row.other]);
 assert.equal(ShellLanguageSwitchV1({locale:row.locale,locked:true,onChange:()=>{throw Error("locked")}}),null);
}
assert.equal(ShellLanguageSwitchV1({locale:"fr",locked:false,onChange:()=>{throw Error("unsupported")}}),null);
console.log("Language switch: localized labels, pressed state, explicit change and lock passed");

const { resolveManifestLabel } = await import(process.cwd() + "/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🏷️labels/🗺️manifest.ts");
const label = {native:{en:"Door",de:"Tür"},reuse:{en:"Opening",de:"Öffnung"}};
assert.equal(resolveManifestLabel(label,"native","en"),"Door");
assert.equal(resolveManifestLabel(label,"reuse","de"),"Öffnung");
assert.equal(resolveManifestLabel(label,"native","fr"),"");
assert.equal(resolveManifestLabel({native:{en:"only"}},"native","en"),"");
console.log("Manifest labels: explicit locale and missing cells passed");
