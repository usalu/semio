import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
const labels = {mod:["Control (Windows/Linux) or Command (Apple)","Strg (Windows/Linux) oder Befehl (Apple)"],shift:["Shift","Umschalt"],arrowleft:["Left arrow","Pfeil links"],delete:["Delete","Entf"],backspace:["Backspace","Rücktaste"]};
function display(binding, language) { return binding.split(",").map(chord => chord.split("+").map(token => labels[token]?.[language] ?? token.toUpperCase()).join(" + ")).join(language ? " oder " : " or "); }
const cases=JSON.parse(readFileSync(new URL("./shortcut-label-cases.json",import.meta.url)));
for(const row of cases) { assert.equal(display(row.keys,0),row.en); assert.equal(display(row.keys,1),row.de); }
console.log(`${cases.length*2} cases passed`);
