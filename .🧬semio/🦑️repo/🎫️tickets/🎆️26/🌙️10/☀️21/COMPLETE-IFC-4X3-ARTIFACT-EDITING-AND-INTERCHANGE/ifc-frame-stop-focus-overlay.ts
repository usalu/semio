/** 🖼️ Restores viewport focus when its Stop button is hidden. */
import assert from "node:assert/strict";
export function restoreFrameStopFocus(source:string):string {
  const opening='function showFrameProgress(value?: number): void {\n  frameControls.hidden = value === undefined;';
  assert.equal(source.split(opening).length,2);
  return source.replace(opening,[
    'function showFrameProgress(value?: number): void {',
    '  const returnFocus = value === undefined && document.activeElement === frameStop;',
    '  frameControls.hidden = value === undefined;',
    '  if (returnFocus && (document.activeElement === frameStop || document.activeElement === document.body)) canvas.focus({preventScroll:true});',
  ].join("\n"));
}
