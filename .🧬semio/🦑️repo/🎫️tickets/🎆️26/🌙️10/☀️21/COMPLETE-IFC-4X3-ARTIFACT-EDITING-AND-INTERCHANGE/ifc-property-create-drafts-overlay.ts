export function source(input: string): string {
  const replace = (before: string, after: string) => {
    if (input.split(before).length !== 2) throw Error("property creation draft anchor");
    input = input.replace(before, () => after);
  };
  replace(`    inspectedProperties?: ScalarProperty[];
  } | undefined;`, `    inspectedProperties?: ScalarProperty[];
    propertyOnly: boolean;
  } | undefined;`);
  replace(`    staged = { preview, visibility, structure, preferred, inspectedPlacement, inspectedProperties };`, `    staged = { preview, visibility, structure, preferred, inspectedPlacement, inspectedProperties, propertyOnly };`);
  replace(`    if (staged.structure) {
      current.entities = staged.structure.entities;`, `    if (staged.structure) {
      const samePropertyOwner = staged.propertyOnly && focus.property !== undefined && staged.preferred === entity.value && committedEntity === entity.value;
      const selected = samePropertyOwner ? selectedProperty() : undefined;
      const draft = selected && propertyDraftChanged(selected) ? { id: selected.id, value: propertyValue.value, number: propertyNumber.value, choice: propertyBoolean.value, type: propertySetType.value, locale: propertyNumberLocale } : undefined;
      current.entities = staged.structure.entities;`);
  replace(`      readEntity(true, focus.property === undefined ? undefined : String(focus.property));
      showSpatialRows();`, `      if (samePropertyOwner) {
        showProperties(String(draft?.id ?? focus.property));
        if (draft && selectedProperty()?.id === draft.id) {
          propertyValue.value = draft.value;
          propertyNumber.value = draft.number;
          propertyBoolean.value = draft.choice;
          propertySetType.value = draft.type;
          propertyNumberLocale = draft.locale;
          updateControls();
        }
      } else readEntity(true, focus.property === undefined ? undefined : String(focus.property));
      showSpatialRows();`);
  return input;
}
