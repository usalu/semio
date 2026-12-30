export function source(input: string): string {
  const replace = (before: string, after: string) => {
    if (input.split(before).length !== 2) throw Error("opening text draft anchor");
    input = input.replace(before, () => after);
  };
  replace(`openingRelation?: bigint; columnSection?:`, `openingRelation?: bigint; openingTextOwner?: string; columnSection?:`);
  replace(`      const samePropertyOwner = staged.propertyOnly`, `      const oldEntity = current.entities.get(entity.value), nextEntity = staged.structure.entities.get(entity.value);
      const textKey = field.value as TextField, oldText = oldEntity?.fields.get(textKey), nextText = nextEntity?.fields.get(textKey);
      const preserveOpeningText = focus.openingTextOwner === entity.value && committedEntity === entity.value && staged.preferred === entity.value && name.value !== loadedTextField && oldEntity?.typeName === nextEntity?.typeName && oldText !== undefined && nextText !== undefined && oldText.index === nextText.index && oldText.value === nextText.value && oldText.editable === nextText.editable && oldText.optional === nextText.optional ? { key: textKey, value: name.value } : undefined;
      const samePropertyOwner = staged.propertyOnly`);
  replace(`      } else readEntity(true, focus.property === undefined ? undefined : String(focus.property));
      showSpatialRows();`, `      } else {
        readEntity(!preserveOpeningText, focus.property === undefined ? undefined : String(focus.property));
        if (preserveOpeningText && committedEntity === focus.openingTextOwner && committedField === preserveOpeningText.key) {
          name.value = preserveOpeningText.value;
          refreshUnloadProtection();
          updateControls();
        }
      }
      showSpatialRows();`);
  replace(`const staged = stageEdit(current, control, target ? { product: String(target.hostId), openingRelation: target.relationId } : {});`, `const staged = stageEdit(current, control, target ? { product: String(target.hostId), openingRelation: target.relationId } : { openingTextOwner: String(selectedId) });`);
  return input;
}
