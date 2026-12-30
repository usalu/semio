import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {unsetOwner,sourceFile as ownerFile,preimage as ownerHash} from "./ifc-unset-owner-overlay.ts";
import {unsetSource,sourceFile as sourceFile,preimage as sourceHash} from "./ifc-unset-source-overlay.ts";
const dir=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const app=resolve(dir,"app.ts"),html=resolve(dir,"index.html");
const hash=(s:string)=>createHash("sha256").update(s).digest("hex");
function read(path:string,pin:string){const s=readFileSync(path,"utf8");if(hash(s)!==pin)throw Error("unset preimage "+path);return s}
function replace(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error("unset app anchor: "+a.slice(0,100));return s.replace(a,b)}
export function axislessUnsetUpdates(){
let p=unsetOwner(read(ownerFile,ownerHash));
p+=`
export function refreshPropertyNominal(property: ScalarProperty, nominal: IfcValue): void {
 if (property.quantity) return;
 if (nominal.kind === "unset") { property.kind = "unset"; property.type = ""; property.value = ""; return; }
 if (nominal.kind !== "typedValue" || nominal.value.items.length !== 1) return;
 const type = nominal.value.name, kind = propertyKinds.get(type) ?? (ifcRealPropertyUnits.has(type) ? "real" : undefined);
 if (!kind) return;
 const value = propertyScalar(kind, nominal.value.items[0], type);
 if (value !== undefined) { property.kind = kind; property.type = type; property.value = value; }
}
`;
let a=read(app,"c56fb91d4cb7291ee60e5aa62809a25ec9c20271368299aa269ec064cd759782");
a=replace(a,'import { authoredPropertyValue, editPropertyScalar, inspectScalarProperties,','import { refreshPropertyNominal, authoredPropertyValue, editPropertyScalar, inspectScalarProperties,');
a=replace(a,'const propertyApply = element<HTMLButtonElement>("property-apply");',`const propertyApply = element<HTMLButtonElement>("property-apply");
const propertySetType = element<HTMLSelectElement>("property-set-type");
const propertyUnset = element<HTMLButtonElement>("property-unset");
const unsetKinds: Record<string, "text" | "integer" | "real" | "boolean"> = { IFCLABEL:"text", IFCIDENTIFIER:"text", IFCTEXT:"text", IFCINTEGER:"integer", IFCREAL:"real", IFCBOOLEAN:"boolean", IFCLOGICAL:"boolean" };`);
a=replace(a,'  const numeric = property?.kind === "real" || property?.kind === "integer";\n  element("property-text-field").hidden = property?.kind !== "text";',`  const choosing = property?.kind === "unset";
  const chosenKind = choosing ? unsetKinds[propertySetType.value] : property?.kind;
  const numeric = chosenKind === "real" || chosenKind === "integer";
  element("property-set-type-field").hidden = !choosing;
  propertySetType.disabled = propertyLocked || property?.unit !== undefined;
  propertyUnset.hidden = !property || property.quantity || choosing || property.shared || property.unit !== undefined;
  propertyUnset.disabled = propertyLocked;
  if (locale) {
    element("property-set-type-label").textContent = labels[locale].propertyType;
    element("property-set-type-prompt").textContent = labels[locale].emptyField;
    propertyUnset.textContent = labels[locale].unset;
  }
  element("property-text-field").hidden = chosenKind !== "text";`);
a=replace(a,'element("property-boolean-field").hidden = property?.kind !== "boolean";','element("property-boolean-field").hidden = chosenKind !== "boolean";');
a=replace(a,'propertyNumber.inputMode = property?.kind === "integer" ? "numeric" : "decimal";','propertyNumber.inputMode = chosenKind === "integer" ? "numeric" : "decimal";');
a=replace(a,'const logical = property?.type === "IFCLOGICAL";','const logical = (choosing ? propertySetType.value : property?.type) === "IFCLOGICAL";');
a=replace(a,'propertyApply.disabled = propertyLocked;','propertyApply.disabled = propertyLocked || (choosing && (!unsetKinds[propertySetType.value] || property?.unit !== undefined));');
a=replace(a,'  if (property.kind === "text") return propertyValue.value !== property.value.replace(/\\r\\n?/gu, "\\n");','  if (property.kind === "unset") return propertySetType.value !== "";\n  if (property.kind === "text") return propertyValue.value !== property.value.replace(/\\r\\n?/gu, "\\n");');
a=replace(a,'  committedProperty=propertySelector.value;\n  reflectProperty(selectedProperty());','  committedProperty=propertySelector.value;\n  propertySetType.value = "";\n  reflectProperty(selectedProperty());');
a=replace(a,'propertyForm.onsubmit = event => {',`propertySetType.onchange = () => {
  propertyValue.value = "";
  propertyNumber.value = "";
  propertyBoolean.value = propertySetType.value === "IFCLOGICAL" ? "U" : "T";
  updateControls();
};
async function transitionUnsetProperty(current: Model, property: ScalarProperty, value: IfcValue, control: OperationControl) {
  const source = current.source;
  if (source.edition !== "IFC4X3_ADD2") throw Error("property.owner");
  const options = editControl(control);
  const history = source.history ?? await IfcEditHistory.create(source.snapshot, "persistedLocal", options);
  const revision = history.revision, selected = entity.value;
  const snapshot = await history.readSnapshot(options);
  const rows = await inspectScalarProperties(snapshot, BigInt(selected), control);
  const row = rows.find(candidate => candidate.id === property.id);
  if (model !== current || current.source !== source || entity.value !== selected || selectedProperty() !== property || history.revision !== revision ||
      !row || row.shared || row.typeOwner !== undefined || row.unit !== undefined || row.quantity || row.index !== property.index ||
      row.setId !== property.setId || row.kind !== property.kind || row.type !== property.type || row.value !== property.value)
    throw Error("property.owner");
  if (value.kind === "unset" ? row.kind === "unset" : row.kind !== "unset") throw Error("property.state");
  control.signal.throwIfAborted();
  const edit = await history.executeAsync({ mutation: "setEntityValue", id: row.id, index: row.index, path: [], value }, revision, options);
  showEdit(current, history, edit);
}
propertyUnset.onclick = () => {
  const current = model, property = selectedProperty();
  if (!current || !property || property.kind === "unset" || property.unit !== undefined || property.shared || property.quantity) return;
  void operate("applying", control => transitionUnsetProperty(current, property, {kind:"unset"}, control));
};
propertyForm.onsubmit = event => {`);
a=replace(a,'  if (property.kind === "text" && !propertyDraftChanged(property)) {',`  if (property.kind === "unset") {
    const type = propertySetType.value, kind = unsetKinds[type], language = locale;
    if (!kind || property.unit !== undefined) return;
    const input = kind === "text" ? propertyValue.value : kind === "boolean" ? propertyBoolean.value : propertyNumber.value;
    void operate("applying", async control => {
      const scalar = editPropertyScalar({kind, type}, input, language);
      await runIfcIoSteps(checkIfcValueDomainSteps(ifc4x3Catalog, {kind:"named",name:type}, scalar), control, "validate-property-value");
      await transitionUnsetProperty(current, property, {kind:"typedValue",value:{name:type,items:[scalar]}}, control);
    });
    return;
  }
  if (property.kind === "text" && !propertyDraftChanged(property)) {`);
a=replace(a,'      if (property && nominal) {\n        const scalar = property.quantity ? nominal : nominal.kind === "typedValue" && nominal.value.name === property.type ? nominal.value.items[0] : undefined;',`      if (property && nominal) {
        const previousKind = property.kind;
        if (!property.quantity) refreshPropertyNominal(property, nominal);
        if (previousKind !== "unset" && property.kind === "unset" && propertySelector.value === String(id)) propertySetType.value = "";
        const scalar = property.quantity ? nominal : nominal.kind === "unset" ? nominal : nominal.kind === "typedValue" && nominal.value.name === property.type ? nominal.value.items[0] : undefined;`);
a=replace(a,'      : property?.shared ? labels[locale].propertyShared : properties?.length === 0 ? labels[locale].propertyEmpty : "")','      : property?.shared ? labels[locale].propertyShared : property?.kind === "unset" && property.unit !== undefined ? (locale === "de" ? "Wert mit expliziter Einheit nicht bearbeitbar" : "Value with an explicit unit cannot be edited") : property?.kind === "unset" ? labels[locale].emptyField : properties?.length === 0 ? labels[locale].propertyEmpty : "")');
a=replace(a,'propertyNumber.onpaste = event => guardNumericPropertyPaste(event, propertyNumber, selectedProperty()?.kind === "integer");','propertyNumber.onpaste = event => guardNumericPropertyPaste(event, propertyNumber, selectedProperty()?.kind === "integer" || selectedProperty()?.kind === "unset" && propertySetType.value === "IFCINTEGER");');
a=replace(a,'  undo.disabled = locked || opening || !history?.canUndo;\n  redo.disabled = locked || opening || !history?.canRedo;',`  const unsetDraftPending = selectedProperty()?.kind === "unset" && propertySetType.value !== "";
  undo.disabled = locked || opening || !history?.canUndo || unsetDraftPending;
  redo.disabled = locked || opening || !history?.canRedo || unsetDraftPending;`);
a=replace(a,'  if (!current) return;\n  const source = current.source;\n  if (source.edition !== "IFC4X3_ADD2") {','  if (!current || selectedProperty()?.kind === "unset" && propertySetType.value !== "") return;\n  const source = current.source;\n  if (source.edition !== "IFC4X3_ADD2") {');
a=replace(a,'property?.kind === "unset" ? labels[locale].emptyField', 'property?.kind === "unset" ? (propertySetType.value ? (locale === "de" ? "Auswahl übernehmen oder zurücksetzen, um den Verlauf zu ändern" : "Apply or clear the choice to change history") : labels[locale].emptyField)');
let h=read(html,"272b060e7b59598fb9aa3a1a1f1c609d7be1d053f4ae5d123da2fb28cfcd7e42");
h=replace(h,'                <span id="property-type"></span>',`                <span id="property-type"></span>
                <label id="property-set-type-field" hidden><span id="property-set-type-label"></span> <select id="property-set-type"><option id="property-set-type-prompt" value="" selected></option><option value="IFCLABEL">IFCLABEL</option><option value="IFCIDENTIFIER">IFCIDENTIFIER</option><option value="IFCTEXT">IFCTEXT</option><option value="IFCINTEGER">IFCINTEGER</option><option value="IFCREAL">IFCREAL</option><option value="IFCBOOLEAN">IFCBOOLEAN</option><option value="IFCLOGICAL">IFCLOGICAL</option></select></label>
                <button type="button" id="property-unset" hidden></button>`);
return new Map([[app,a],[html,h],[ownerFile,p],[sourceFile,unsetSource(read(sourceFile,sourceHash))]]);
}
