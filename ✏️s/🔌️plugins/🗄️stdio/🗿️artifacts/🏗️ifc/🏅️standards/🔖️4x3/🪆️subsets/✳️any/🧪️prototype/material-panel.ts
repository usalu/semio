import type { IfcMaterialAssignment, IfcMaterialInspection, IfcMaterialNode } from "./material-inspector.ts";

type Language = "en" | "de";
type MaterialKey = { model: object; selected: string; revision: number | object; selectionIsType: boolean };
type Context = { language?: Language; key?: MaterialKey; locked: boolean };
type Elements = {
  group: HTMLElement; inspect: HTMLButtonElement; view: HTMLElement; title: HTMLElement;
  description: HTMLElement; status: HTMLElement; attributes: HTMLElement; rows: HTMLOListElement;
  back: HTMLButtonElement; pages: HTMLElement; previous: HTMLButtonElement; next: HTMLButtonElement;
  authoring: HTMLDetailsElement; form: HTMLFormElement; formTitle: HTMLElement; kind: HTMLSelectElement; kindLabel: HTMLElement;
  newOption: HTMLOptionElement; existingOption: HTMLOptionElement; newField: HTMLElement; name: HTMLInputElement; nameLabel: HTMLElement;
  existingField: HTMLElement; existing: HTMLSelectElement; existingLabel: HTMLElement; choices: HTMLElement; choiceStatus: HTMLElement;
  choicePrevious: HTMLButtonElement; choiceNext: HTMLButtonElement; apply: HTMLButtonElement; remove: HTMLButtonElement;
};
export type MaterialChoice = { kind: "new"; name: string } | { kind: "existing"; id: bigint };
type MaterialReplacement = NonNullable<IfcMaterialInspection["reassignable"]>;
export type MaterialEdit = { kind:"rename";revision:string;relation:bigint;material:bigint;value:string } | { kind: "assign"; material: MaterialChoice }
  | { kind: "replace"; replacement: MaterialReplacement; material: MaterialChoice }
  | { kind: "remove"; replacement: MaterialReplacement };

const labels = {
  en: {
    inspect: "Inspect materials", assignments: "Material assignments", occurrence: "Occurrence", type: "Type", viaType: "via",
    invalidIProfile: "Invalid or unsupported I-section dimensions", unset: "No material assigned", unresolved: "Unresolved unit", empty: "No material assignments", warnings: "Material findings",
    back: "Back to parent", previous: "Previous materials", next: "Next materials",
    rename:"Rename private material", applyRename:"Apply material name", resetName:"Reset material name", assign: "Assign material", kind: "Material source", new: "New material", existing: "Existing material",
    name: "Material name", apply: "Apply assignment", replace: "Replace material", applyReplacement: "Apply replacement", remove: "Remove material assignment",
    attributes: { OVERALLWIDTH: "Overall width", OVERALLDEPTH: "Overall depth", WEBTHICKNESS: "Web thickness", FLANGETHICKNESS: "Flange thickness", FILLETRADIUS: "Fillet radius", LAYERTHICKNESS: "Layer thickness", ISVENTILATED: "Ventilated", CATEGORY: "Category", PRIORITY: "Priority",
      LAYERSETDIRECTION: "Layer set direction", DIRECTIONSENSE: "Direction", OFFSETFROMLINE: "Offset from reference line",
      REFERENCEEXTENT: "Reference extent", CARDINALPOINT: "Cardinal point", FRACTION: "Fraction" },
  },
  de: {
    inspect: "Materialien prüfen", assignments: "Materialzuordnungen", occurrence: "Instanz", type: "Typ", viaType: "über",
    invalidIProfile: "Ungültige oder nicht unterstützte I-Profil-Abmessungen", unset: "Kein Material zugeordnet", unresolved: "Unbekannte Einheit", empty: "Keine Materialzuordnungen", warnings: "Materialbefunde",
    back: "Eine Ebene zurück", previous: "Vorherige Materialien", next: "Nächste Materialien",
    rename:"Privates Material umbenennen", applyRename:"Materialnamen übernehmen", resetName:"Materialnamen zurücksetzen", assign: "Material zuordnen", kind: "Materialquelle", new: "Neues Material", existing: "Vorhandenes Material",
    name: "Materialname", apply: "Zuordnung übernehmen", replace: "Material ersetzen", applyReplacement: "Ersetzung übernehmen", remove: "Materialzuordnung entfernen",
    attributes: { OVERALLWIDTH: "Gesamtbreite", OVERALLDEPTH: "Gesamthöhe", WEBTHICKNESS: "Stegdicke", FLANGETHICKNESS: "Flanschdicke", FILLETRADIUS: "Ausrundungsradius", LAYERTHICKNESS: "Schichtdicke", ISVENTILATED: "Hinterlüftet", CATEGORY: "Kategorie", PRIORITY: "Priorität",
      LAYERSETDIRECTION: "Richtung des Schichtaufbaus", DIRECTIONSENSE: "Richtungssinn", OFFSETFROMLINE: "Versatz von der Bezugslinie",
      REFERENCEEXTENT: "Bezugsabmessung", CARDINALPOINT: "Kardinalpunkt", FRACTION: "Anteil" },
  },
};
const pageSize = 48;
const matches = (left: MaterialKey, right?: MaterialKey) => right && left.model === right.model &&
  left.selected === right.selected && left.revision === right.revision && left.selectionIsType === right.selectionIsType;

function materialName(node: IfcMaterialNode, text: (typeof labels)[Language]): string {
  if (node.className === "UNSET") return text.unset;
  return [node.id === undefined ? undefined : "#" + node.id, node.className, node.name].filter(Boolean).join(" · ");
}

/** 🪵 Browse a retained material snapshot with bounded assignment and member pages. */
export function createMaterialPanel(elements: Elements, edit: (change: MaterialEdit) => void, navigateType: (type:bigint,origin:HTMLButtonElement,fresh:()=>boolean)=>void) {
  let context: Context = { locked: true };
  let state: { key: MaterialKey; inspection: IfcMaterialInspection; path: number[]; page: number; count: number; stale?: boolean; replacementDirty?: boolean; replacementMode?:boolean } | undefined;
  let choicePage = 0;
  const openType=elements.view.ownerDocument.createElement("button");openType.type="button";openType.id="material-open-type";openType.hidden=true;elements.status.after(openType);openType.onclick=()=>{const captured=state,type=captured?.inspection.inherited?.type;if(!captured||type===undefined||openType.disabled)return;navigateType(type,openType,()=>state===captured&&!!matches(captured.key,context.key)&&!openType.hidden)};
  const replaceNote=elements.form.ownerDocument.createElement("p");replaceNote.id="material-replace-note";replaceNote.hidden=true;elements.form.prepend(replaceNote);
  const resetName=elements.form.ownerDocument.createElement("button");resetName.type="button";resetName.id="material-reset-name";resetName.hidden=true;elements.form.append(resetName);resetName.onclick=()=>{if(state?.inspection.existingOnlyReplacement&&(state.replacementMode||!state.inspection.renameable)&&state.replacementDirty&&!state.stale){elements.form.reset();state.replacementDirty=false;if(state.inspection.renameable)elements.name.value=state.inspection.renameable.value;elements.kind.value="existing";showChoices();return}if(state?.stale&&state.inspection.existingOnlyReplacement){elements.form.reset();close();elements.inspect.focus();return}const name=state?.inspection.renameable?.value;if(name===undefined)return;elements.form.reset();if(state?.stale){close();return;}elements.name.value=name;if(state?.inspection.existingOnlyReplacement)elements.kind.value="existing";reflectForm();};

  const mode=elements.form.ownerDocument.createElement("button");mode.type="button";mode.id="material-edit-mode";mode.hidden=true;elements.form.prepend(mode);mode.onclick=()=>{if(!state||mode.disabled)return;state.replacementMode=!state.replacementMode;reflectForm()};

  elements.name.addEventListener("input",()=>reflectForm());
  elements.existing.addEventListener("change",()=>{if(state?.inspection.existingOnlyReplacement)state.replacementDirty=true;reflectForm()});
  const hiddenPath=()=>!!state?.path.length;
  const reflectForm = () => {
    const inspection = state?.inspection;
    const choices = inspection?.materialChoices ?? [];
    const rename=state?.replacementMode?undefined:inspection?.renameable,existingOnly=!!inspection?.existingOnlyReplacement&&!rename;
    mode.hidden=!(inspection?.renameable&&inspection?.reassignable)||hiddenPath();mode.disabled=context.locked||!!state?.stale||!!state?.replacementDirty||!!inspection?.renameable&&elements.name.value!==inspection.renameable.value;if(context.language)mode.textContent=state?.replacementMode?(context.language==="de"?"Material umbenennen":"Rename material"):(context.language==="de"?"Zuordnung ersetzen":"Replace assignment");
    const hidden = (!inspection?.assignable && !inspection?.reassignable && !rename) || !!state?.path.length;
    const locked = hidden || context.locked || !!state?.stale;
    const existing = !rename && elements.kind.value === "existing" && choices.length > 0;
    const kindField=elements.kind.closest("label");if(kindField)kindField.hidden=!!rename;resetName.hidden=hidden||(!rename&&!(existingOnly&&(state?.stale||state?.replacementDirty)));resetName.disabled=context.locked;
    elements.authoring.hidden = hidden;
    if (context.language) {
      const text = labels[context.language];
      elements.formTitle.textContent = rename?text.rename:inspection?.reassignable ? text.replace : text.assign;
      resetName.textContent=existingOnly?(context.language==="de"?"Auswahl verwerfen und erneut prüfen":"Discard choice and inspect again"):text.resetName;
      elements.apply.textContent = rename?text.applyRename:inspection?.reassignable ? text.applyReplacement : text.apply;
    }
    replaceNote.hidden=hidden||!existingOnly;if(context.language)replaceNote.textContent=context.language==="de"?"Nur die Materialzuordnung dieses Objekts wird ersetzt. Die Eigenschaften des gewählten Materials gelten danach.":"Only this object’s material assignment is replaced. The chosen material’s properties then apply.";
    const description=(elements.existing.getAttribute("aria-describedby")??"").split(/\s+/u).filter(id=>id&&id!=="material-replace-note");if(existingOnly)description.push("material-replace-note");if(description.length)elements.existing.setAttribute("aria-describedby",description.join(" "));else elements.existing.removeAttribute("aria-describedby");
    elements.newOption.disabled=existingOnly;elements.kind.disabled = locked||existingOnly;
    elements.existingOption.disabled = !choices.length;
    elements.newField.hidden = existing;
    elements.name.disabled = hidden || context.locked || existing;elements.name.readOnly=!!state?.stale;
    elements.existingField.hidden = !existing;
    elements.existing.disabled = locked || !existing;
    elements.choices.hidden = !existing || choices.length <= pageSize;
    elements.choicePrevious.disabled = locked || choicePage === 0;
    elements.choiceNext.disabled = locked || (choicePage + 1) * pageSize >= choices.length;
    elements.apply.disabled = locked;
    elements.remove.hidden = !inspection?.reassignable||existingOnly;
    elements.remove.disabled = locked || elements.remove.hidden;
  };

  function showChoices(): void {
    const choices = state?.inspection.materialChoices ?? [];
    const start = choicePage * pageSize;
    elements.existing.replaceChildren(...choices.slice(start, start + pageSize).map(row => new Option(row.name + " · #" + row.id, String(row.id))));
    elements.choiceStatus.textContent = choices.length
      ? (start + 1) + "–" + Math.min(start + pageSize, choices.length) + " / " + choices.length + (state?.inspection.materialChoicesTruncated ? "+" : "")
      : "";
    reflectForm();
  }

  const reflect = () => {
    elements.group.hidden = !context.key;
    elements.inspect.disabled = context.locked || !context.key;
    elements.view.hidden = !state;
    openType.hidden=!state?.inspection.inherited;openType.disabled=context.locked||!state||!matches(state.key,context.key);
    elements.inspect.setAttribute("aria-expanded", String(!elements.view.hidden));
    elements.back.disabled = elements.inspect.disabled;
    elements.previous.disabled = elements.inspect.disabled || !state?.page;
    elements.next.disabled = elements.inspect.disabled || !state || (state.page + 1) * pageSize >= state.count;
    for (const button of elements.rows.querySelectorAll("button")) button.disabled = elements.inspect.disabled;
    reflectForm();
  };

  function render(focus = false): void {
    const current = state;
    if (!current || !context.language) return;
    const text = labels[context.language];
    if(current.inspection.inherited)openType.textContent=(context.language==="de"?"Materialtyp öffnen #":"Open material type #")+current.inspection.inherited.type;
    let node = current.inspection.assignments[current.path[0]!]?.material;
    for (const index of current.path.slice(1)) node = node?.children[index];
    elements.title.textContent = node ? materialName(node, text) : text.assignments;
    elements.description.textContent = node?.description ?? "";
    elements.description.hidden = !node?.description;
    elements.back.hidden = !current.path.length;
    const { diagnostics, assignments } = current.inspection;
    elements.status.textContent = current.stale&&current.inspection.existingOnlyReplacement ? (context.language==="de"?"Die Version hat sich geändert. Die Materialauswahl bleibt erhalten; bitte erneut prüfen.":"The revision changed. The material choice is retained; inspect again.") : current.stale ? (context.language==="de"?"Die Version hat sich geändert. Materialnamen zurücksetzen und erneut prüfen.":"The revision changed. Reset the material name and inspect again.") : current.inspection.occurrenceUnavailable ? (context.language==="de"?"Die direkte Materialzuordnung ist mehrdeutig oder für diese Ansicht nicht verfügbar.":"The direct material assignment is ambiguous or unavailable for this view.") : current.inspection.existingOnlyReplacement ? (context.language==="de"?"Die Zuordnung dieses Objekts kann ersetzt werden; das ursprüngliche Material bleibt unverändert.":"This object’s assignment can be replaced; the original material remains unchanged.") : current.inspection.directReadOnly ? (context.language==="de" ? "Direktes Material · " + current.inspection.directReadOnly.affected + (current.inspection.directReadOnly.affected===1?" zugeordnetes Objekt · Schreibgeschützt.":" zugeordnete Objekte · Schreibgeschützt.") : "Direct material · " + current.inspection.directReadOnly.affected + (current.inspection.directReadOnly.affected===1?" associated object · Read-only.":" associated objects · Read-only.")) : current.inspection.typeLayerReadOnly ? (context.language==="de"?"Typ-Schichtaufbau · "+current.inspection.typeLayerReadOnly.occurrences+" Vorkommen · Schreibgeschützt.":"Type layer set · "+current.inspection.typeLayerReadOnly.occurrences+(current.inspection.typeLayerReadOnly.occurrences===1?" occurrence · Read-only.":" occurrences · Read-only.")) : current.inspection.sharedReadOnly ? (context.language==="de"?"Gemeinsam verwendetes Material ist schreibgeschützt.":"Shared material is read-only.") : diagnostics.length
      ? text.warnings + " · " + diagnostics.length + " · " + diagnostics.slice(0, 8).map(message=>message.replace(/^(#\d+): invalid or unsupported I profile dimensions$/,(_,id:string)=>id+": "+text.invalidIProfile)).join(" · ")
      : current.inspection.renameable?.occurrences !== undefined ? (context.language==="de" ? "Typmaterial · " + current.inspection.renameable.occurrences + " Vorkommen betroffen" : "Type material · " + current.inspection.renameable.occurrences + (current.inspection.renameable.occurrences===1 ? " occurrence affected" : " occurrences affected")) : assignments.length ? "" : text.empty;
    const details = document.createDocumentFragment();
    for (const field of node?.attributes ?? []) {
      const term = document.createElement("dt"), value = document.createElement("dd");
      term.textContent = text.attributes[field.name as keyof typeof text.attributes] ?? field.name;
      value.textContent = field.value + (field.unit ? " " + (field.unit === "unresolved" ? text.unresolved : field.unit) : "") + (field.precision ? " · " + (field.precision === "source" ? (context.language === "de" ? "Quelldezimalzahl" : "Source decimal") : (context.language === "de" ? "Binär64-Näherung" : "Binary64 approximation")) : "");
      details.append(term, value);
    }
    elements.attributes.replaceChildren(details);
    elements.attributes.hidden = elements.attributes.childElementCount === 0;
    const rows: readonly (IfcMaterialAssignment | IfcMaterialNode)[] = node?.children ?? assignments;
    current.count = rows.length;
    elements.pages.hidden = rows.length <= pageSize;
    const start = current.page * pageSize;
    const items = document.createDocumentFragment();
    for (const [offset, row] of rows.slice(start, start + pageSize).entries()) {
      const item = document.createElement("li"), button = document.createElement("button");
      button.type = "button";
      const target = "material" in row ? row.material : row;
      if (target.id !== undefined) button.dataset.materialId = String(target.id);
      button.textContent = "material" in row
        ? [row.scope === "occurrence" && !current.key.selectionIsType ? text.occurrence : text.type, "#" + row.relationId,
          row.typeId === undefined ? undefined : "#" + row.typeId,
          row.typeRelationId === undefined ? undefined : text.viaType + " #" + row.typeRelationId, materialName(target, text)].filter(Boolean).join(" · ")
        : materialName(target, text);
      button.onclick = () => {
        if (state !== current || button.disabled) return;
        current.path.push(start + offset);
        current.page = 0;
        render(true);
      };
      item.append(button);
      items.append(item);
    }
    elements.rows.replaceChildren(items);
    reflect();
    if (focus) elements.title.focus();
  }

  function close(): boolean {
    if (!state) return false;
    state = undefined;
    choicePage = 0;
    elements.form.reset();
    elements.authoring.open = false;
    elements.rows.replaceChildren();
    elements.attributes.replaceChildren();
    showChoices();
    reflect();
    return true;
  }

  elements.kind.onchange = reflectForm;
  elements.choicePrevious.onclick = () => {
    if (elements.choicePrevious.disabled) return;
    choicePage--;
    showChoices();
  };
  elements.choiceNext.onclick = () => {
    if (elements.choiceNext.disabled) return;
    choicePage++;
    showChoices();
  };
  elements.form.onsubmit = event => {
    event.preventDefault();
    if (elements.apply.disabled) return;
    const rename=state?.replacementMode?undefined:state?.inspection.renameable;if(rename){edit({kind:"rename",revision:rename.revision,relation:rename.relation,material:rename.material,value:elements.name.value});return;}
    const material: MaterialChoice = elements.kind.value === "existing" && elements.existing.value
      ? { kind: "existing", id: BigInt(elements.existing.value) }
      : { kind: "new", name: elements.name.value.trim() };
    if (material.kind === "new" && !material.name) return;
    const replacement = state?.inspection.reassignable;
    edit(replacement ? { kind: "replace", replacement, material } : { kind: "assign", material });
  };

  elements.remove.onclick = () => {
    const replacement = state?.inspection.reassignable;
    if (!elements.remove.disabled && replacement) edit({ kind: "remove", replacement });
  };

  elements.back.onclick = () => {
    if (!state || elements.back.disabled) return;
    const previous = state.path.pop();
    if (previous === undefined) return;
    state.page = Math.floor(previous / pageSize);
    render();
    const row = elements.rows.querySelectorAll("button").item(previous % pageSize);
    (row ?? elements.title).focus();
  };
  elements.previous.onclick = () => {
    if (!state || elements.previous.disabled) return;
    state.page--;
    render(true);
  };
  elements.next.onclick = () => {
    if (!state || elements.next.disabled) return;
    state.page++;
    render(true);
  };

  return {
    acceptedReplacement(relation:bigint,value:bigint):void {if(state?.inspection.existingOnlyReplacement&&state.inspection.reassignable?.relation===relation&&elements.existing.value===String(value))state.replacementDirty=false},
    acceptedRename(relation:bigint,material:bigint,value:string):void {const rename=state?.inspection.renameable;if(!state||!rename||rename.relation!==relation||rename.material!==material||elements.name.value!==value)return;state.inspection={...state.inspection,renameable:{...rename,value}};} ,
    close,
    update(next: Context): void {
      const translated = context.language !== next.language;
      context = next;
      if (translated && next.language) {
        const text = labels[next.language];
        elements.inspect.textContent = text.inspect;
        elements.back.textContent = text.back;
        elements.previous.textContent = text.previous;
        elements.next.textContent = text.next;
        elements.kindLabel.textContent = text.kind;
        elements.newOption.textContent = text.new;
        elements.existingOption.textContent = text.existing;
        elements.nameLabel.textContent = text.name;
        elements.existingLabel.textContent = text.existing;
        elements.choicePrevious.textContent = text.previous;
        elements.choiceNext.textContent = text.next;
        elements.remove.textContent = text.remove;
      }
      if (state && !matches(state.key, next.key)) {const old=state,rename=old.inspection.renameable;if(next.key&&old.key.model===next.key.model&&old.key.selected===next.key.selected&&old.key.selectionIsType===next.key.selectionIsType&&(rename&&elements.name.value!==rename.value||old.inspection.existingOnlyReplacement&&old.replacementDirty)){old.stale=true;render();}else close();}
      else if (translated && state) render();
      else reflect();
    },
    publish(key: MaterialKey, inspection: IfcMaterialInspection): void {
      if (!matches(key, context.key)) return;
      state = { key, inspection, path: [], page: 0, count: 0 };
      choicePage = 0;
      elements.form.reset();
      if(inspection.existingOnlyReplacement)elements.kind.value="existing";
      if(inspection.renameable)elements.name.value=inspection.renameable.value;
      elements.authoring.open = false;
      showChoices();
      render(true);
    },
  };
}
