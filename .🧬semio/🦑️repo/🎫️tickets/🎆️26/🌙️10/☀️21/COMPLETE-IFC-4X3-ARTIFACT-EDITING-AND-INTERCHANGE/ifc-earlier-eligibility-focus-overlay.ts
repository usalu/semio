/** ⌨️ Keeps the eligibility command focused during its own worker request. */
import assert from "node:assert/strict";

export function retainEarlierEligibilityFocus(source: string): string {
  const declaration='checkButton.disabled=locked||pending||!revision||!text;if(text)checkButton.textContent=text.check;';
  assert.equal(source.split(declaration).length,2);
  return source.replace(declaration,"\n  const checking = phase === \"checking\";\n  checkButton.disabled = locked || pending && !checking || !revision || !text;\n  if (checking && !checkButton.disabled) checkButton.setAttribute(\"aria-disabled\", \"true\");\n  else checkButton.removeAttribute(\"aria-disabled\");\n  if(text)checkButton.textContent=text.check;");
}
