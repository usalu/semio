/** ⌨️ Restores refinement focus when its operation released the focused control. */
import assert from "node:assert/strict";

export function preserveRefineFocus(source:string):string {
  const sectionStart="refineOpenings.onclick = () => {";
  const sectionEnd='const replaceModel = document.createElement("dialog");';
  const start=source.indexOf(sectionStart);
  const end=source.indexOf(sectionEnd,start);
  assert.ok(start>=0&&end>start&&source.indexOf(sectionStart,start+1)===-1);
  let section=source.slice(start,end);
  const operation='  void operate("refiningOpenings", async control => {';
  const before='    if (document.activeElement === refineOpenings) canvas.focus();\n  });';
  const after=`  }).then(() => {
    const active = document.activeElement;
    if (!restoreFocus || model !== current || current.source !== source ||
      (active !== document.body && active !== refineOpenings)) return;
    if (refineOpenings.hidden || refineOpenings.disabled) canvas.focus();
    else refineOpenings.focus({ preventScroll: true });
  });`;
  assert.equal(section.split(operation).length,2);
  assert.equal(section.split(before).length,2);
  section=section.replace(operation,"  const restoreFocus = document.activeElement === refineOpenings;\n"+operation).replace(before,after);
  return source.slice(0,start)+section+source.slice(end);
}
