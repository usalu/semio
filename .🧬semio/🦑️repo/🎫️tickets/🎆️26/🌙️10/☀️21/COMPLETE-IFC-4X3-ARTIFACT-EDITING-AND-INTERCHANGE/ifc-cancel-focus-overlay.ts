/** ⌨️ Restores an operation's initiating focus when Cancel loses its active state. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
export const app=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
export const appPreimage="df32a64d8447854aedc5613e38ed9d33e2ad22cf519ae7aa15a8fccbe3a15f27";
export function restoreCancelFocus(source:string):string {
  const opening='  const active: ActiveOperation = { kind, controller, phase: kind, progress: "" };';
  const finallyBody='    if (operation?.controller === controller) {\n      operation = undefined;\n      updateControls();\n    }';
  assert.equal(source.split(opening).length,2);
  assert.equal(source.split(finallyBody).length,2);
  return source.replace(opening,'  const focusOrigin = document.activeElement;\n'+opening).replace(finallyBody,[
    '    if (operation?.controller === controller) {',
    '      const returnFocus = document.activeElement === cancel;',
    '      operation = undefined;',
    '      updateControls();',
    '      if (returnFocus && (document.activeElement === cancel || document.activeElement === document.body)) {',
    '        const target = focusOrigin instanceof HTMLElement && focusOrigin.isConnected && focusOrigin !== cancel && focusOrigin !== document.body ? focusOrigin : file;',
    '        target.focus({preventScroll:true});',
    '        if (document.activeElement !== target) file.focus({preventScroll:true});',
    '      }',
    '    }',
  ].join("\n"));
}
export function cancelFocusUpdate():string {
  const source=readFileSync(app,"utf8");
  assert.equal(createHash("sha256").update(source).digest("hex"),appPreimage);
  return restoreCancelFocus(source);
}
