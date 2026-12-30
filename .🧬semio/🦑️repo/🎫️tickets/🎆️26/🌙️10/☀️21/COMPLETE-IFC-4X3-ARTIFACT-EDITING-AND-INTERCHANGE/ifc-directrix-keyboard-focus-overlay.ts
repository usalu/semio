/** ⌨️ Keeps the selected directrix control focused during its own work. */
import assert from "node:assert/strict";

export function restoreDirectrixKeyboardFocus(source: string): string {
  const button = '  directrixToggle.disabled=locked||opening||!model||model.source.edition!=="IFC4X3_ADD2"||selected?.typeName!=="IFCREINFORCINGBAR"||!!model.typePreview||!!activeSection(model)||!placedPreview(model)?.meshes.length||!!model.visibility?.hidden.has(committedEntity)||!!model.isolation&&model.isolation.id!==committedEntity;';
  assert.equal(source.split(button).length,2);
  const updated = source.replace(button,`  const preparingDirectrix = operation?.kind === "directrixPreview";
  directrixToggle.disabled = locked && !preparingDirectrix || opening || !model || model.source.edition !== "IFC4X3_ADD2" ||
    selected?.typeName !== "IFCREINFORCINGBAR" || !!model.typePreview || !!activeSection(model) ||
    !placedPreview(model)?.meshes.length || !!model.visibility?.hidden.has(committedEntity) ||
    !!model.isolation && model.isolation.id !== committedEntity;
  if (preparingDirectrix && !directrixToggle.disabled) directrixToggle.setAttribute("aria-disabled", "true");
  else directrixToggle.removeAttribute("aria-disabled");`);
  const clicked = 'directrixToggle.onclick = () => {\n if(directrixToggle.disabled)return;';
  assert.equal(updated.split(clicked).length,2);
  return updated.replace(clicked,'directrixToggle.onclick = () => {\n if(directrixToggle.disabled || operation)return;');
}
