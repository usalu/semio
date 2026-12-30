import assert from "node:assert/strict";

/** ⌨️ Explains how to move the measurement view with a keyboard. */
export function source(input:string):string {
 const updates=[
  ['Enter uses the viewport center. Escape ends measurement.','Shift + arrow keys pan the view under the center marker. Enter uses the viewport center. Escape ends measurement.'],
  ['Die Eingabetaste verwendet die Ansichtsmitte. Escape beendet die Messung.','Umschalt- und Pfeiltasten verschieben die Ansicht unter der Mittenmarkierung. Die Eingabetaste verwendet die Ansichtsmitte. Escape beendet die Messung.'],
 ] as const;
 for(const [before,after] of updates){assert.equal(input.split(before).length,2);input=input.replace(before,after)}
 return input;
}
