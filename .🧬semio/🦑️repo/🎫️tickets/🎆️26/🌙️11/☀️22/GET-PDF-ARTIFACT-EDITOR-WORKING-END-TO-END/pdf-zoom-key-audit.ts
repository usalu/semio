import assert from 'node:assert/strict';
import {keyboardEventMatchesChord as match} from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts';
import {parseOwnedHotkeyChords as parse,keyboardEventMatchesOwnedHotkey as owned} from '../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔨️modules/🕹️control-keybinding-context/🟦️.tsx';
import {ariaKeyshortcutsText as aria} from '../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔨️modules/🔤️keybinding-text-interpretation/🟦️.ts';
import {keybindingCaptureStepV1 as capture} from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📌️ChromePanels/⌨️settings-keybindings/🟦️.tsx';
const cases=[{id:'us-equal',key:'=',code:'Equal',shiftKey:false,expected:true},{id:'de-plus',key:'+',code:'BracketRight',shiftKey:false,expected:false},{id:'us-shift-equal',key:'+',code:'Equal',shiftKey:true,expected:false},{id:'numpad-plus',key:'+',code:'NumpadAdd',shiftKey:false,expected:false}];
for(const row of cases){const event={ctrlKey:true,metaKey:false,altKey:false,...row} as KeyboardEvent;assert.equal(match(event,'mod+='),row.expected,row.id+' shell');assert.equal(parse('mod+=',false).some(chord=>owned(event,chord)),row.expected,row.id+' owned');assert.equal(match(event,'mod+plus'),false,row.id+' shell plus');assert.equal(parse('mod+plus',false).some(chord=>owned(event,chord)),false,row.id+' owned plus');assert.equal(match(event,'mod+shift+='),false,row.id+' shifted equal');}
assert.deepEqual(capture({key:'+',ctrlKey:true,metaKey:false,altKey:false,shiftKey:false}),{kind:'chord',chord:'ctrl++'});
assert.deepEqual(capture({key:'+',ctrlKey:true,metaKey:false,altKey:false,shiftKey:true}),{kind:'chord',chord:'ctrl+shift++'});
assert.equal(aria('mod+plus,mod+shift+=','Win32'),'Control+plus Control+Shift+=');
console.log(JSON.stringify({cases:cases.length,shell:'keyboardEventMatchesChord',owned:'parseOwnedHotkeyChords/keyboardEventMatchesOwnedHotkey',aria:'Control+plus Control+Shift+=',status:'current source observation only'}));
