/** 🔎 Keeps the initiating inspector command focused during its property query. */
import assert from "node:assert/strict";

export function retainEarlierInspectorFocus(source: string): string {
  const declaration='  group.hidden=!owner;inspectButton.disabled=!owner||!text||locked||pending;cancel.hidden=!pending;cancel.disabled=false;';
  assert.equal(source.split(declaration).length,2);
  return source.replace(declaration,`  group.hidden=!owner;
  const querying = phase === "querying";
  inspectButton.disabled = !owner || !text || locked || pending && !querying;
  if (querying && !inspectButton.disabled) inspectButton.setAttribute("aria-disabled", "true");
  else inspectButton.removeAttribute("aria-disabled");
  cancel.hidden=!pending;
  cancel.disabled=false;`);
}
