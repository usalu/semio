import type { IfcMaterialAssignment, IfcMaterialInspection, IfcMaterialNode } from "./material-inspector.ts";

type Language = "en" | "de";
type MaterialKey = { model: object; selected: string; revision: number; selectionIsType: boolean };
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
export type MaterialEdit = { kind: "assign"; material: MaterialChoice }
  | { kind: "replace"; replacement: MaterialReplacement; material: MaterialChoice }
  | { kind: "remove"; replacement: MaterialReplacement };

const labels = {
  en: {
    inspect: "Inspect materials", assignments: "Material assignments", occurrence: "Occurrence", type: "Type", viaType: "via",
    unset: "No material assigned", unresolved: "Unresolved unit", empty: "No material assignments", warnings: "Material findings",
    back: "Back to parent", previous: "Previous materials", next: "Next materials",
    assign: "Assign material", kind: "Material source", new: "New material", existing: "Existing material",
    name: "Material name", apply: "Apply assignment", replace: "Replace material", applyReplacement: "Apply replacement", remove: "Remove material assignment",
    attributes: { LAYERTHICKNESS: "Layer thickness", ISVENTILATED: "Ventilated", CATEGORY: "Category", PRIORITY: "Priority",
      LAYERSETDIRECTION: "Layer set direction", DIRECTIONSENSE: "Direction", OFFSETFROMLINE: "Offset from reference line",
      REFERENCEEXTENT: "Reference extent", CARDINALPOINT: "Cardinal point", FRACTION: "Fraction" },
  },
  de: {
    inspect: "Materialien prüfen", assignments: "Materialzuordnungen", occurrence: "Instanz", type: "Typ", viaType: "über",
    unset: "Kein Material zugeordnet", unresolved: "Unbekannte Einheit", empty: "Keine Materialzuordnungen", warnings: "Materialbefunde",
    back: "Eine Ebene zurück", previous: "Vorherige Materialien", next: "Nächste Materialien",
    assign: "Material zuordnen", kind: "Materialquelle", new: "Neues Material", existing: "Vorhandenes Material",
    name: "Materialname", apply: "Zuordnung übernehmen", replace: "Material ersetzen", applyReplacement: "Ersetzung übernehmen", remove: "Materialzuordnung entfernen",
    attributes: { LAYERTHICKNESS: "Schichtdicke", ISVENTILATED: "Hinterlüftet", CATEGORY: "Kategorie", PRIORITY: "Priorität",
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
export function createMaterialPanel(elements: Elements, edit: (change: MaterialEdit) => void) {
  let context: Context = { locked: true };
  let state: { key: MaterialKey; inspection: IfcMaterialInspection; path: number[]; page: number; count: number } | undefined;
  let choicePage = 0;

  const reflectForm = () => {
    const inspection = state?.inspection;
    const choices = inspection?.materialChoices ?? [];
    const hidden = (!inspection?.assignable && !inspection?.reassignable) || !!state?.path.length;
    const locked = hidden || context.locked;
    const existing = elements.kind.value === "existing" && choices.length > 0;
    elements.authoring.hidden = hidden;
    if (context.language) {
      const text = labels[context.language];
      elements.formTitle.textContent = inspection?.reassignable ? text.replace : text.assign;
      elements.apply.textContent = inspection?.reassignable ? text.applyReplacement : text.apply;
    }
    elements.kind.disabled = locked;
    elements.existingOption.disabled = !choices.length;
    elements.newField.hidden = existing;
    elements.name.disabled = locked || existing;
    elements.existingField.hidden = !existing;
    elements.existing.disabled = locked || !existing;
    elements.choices.hidden = !existing || choices.length <= pageSize;
    elements.choicePrevious.disabled = locked || choicePage === 0;
    elements.choiceNext.disabled = locked || (choicePage + 1) * pageSize >= choices.length;
    elements.apply.disabled = locked;
    elements.remove.hidden = !inspection?.reassignable;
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
    let node = current.inspection.assignments[current.path[0]!]?.material;
    for (const index of current.path.slice(1)) node = node?.children[index];
    elements.title.textContent = node ? materialName(node, text) : text.assignments;
    elements.description.textContent = node?.description ?? "";
    elements.description.hidden = !node?.description;
    elements.back.hidden = !current.path.length;
    const { diagnostics, assignments } = current.inspection;
    elements.status.textContent = diagnostics.length
      ? text.warnings + " · " + diagnostics.length + " · " + diagnostics.slice(0, 8).join(" · ")
      : assignments.length ? "" : text.empty;
    const details = document.createDocumentFragment();
    for (const field of node?.attributes ?? []) {
      const term = document.createElement("dt"), value = document.createElement("dd");
      term.textContent = text.attributes[field.name as keyof typeof text.attributes] ?? field.name;
      value.textContent = field.value + (field.unit ? " " + (field.unit === "unresolved" ? text.unresolved : field.unit) : "");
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
    state.path.pop();
    state.page = 0;
    render(true);
  };
  elements.previous.onclick = () => {
    if (!state || elements.previous.disabled) return;
    state.page--;
    render();
  };
  elements.next.onclick = () => {
    if (!state || elements.next.disabled) return;
    state.page++;
    render();
  };

  return {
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
      if (state && !matches(state.key, next.key)) close();
      else if (translated && state) render();
      else reflect();
    },
    publish(key: MaterialKey, inspection: IfcMaterialInspection): void {
      if (!matches(key, context.key)) return;
      state = { key, inspection, path: [], page: 0, count: 0 };
      choicePage = 0;
      elements.form.reset();
      elements.authoring.open = false;
      showChoices();
      render(true);
    },
  };
}
