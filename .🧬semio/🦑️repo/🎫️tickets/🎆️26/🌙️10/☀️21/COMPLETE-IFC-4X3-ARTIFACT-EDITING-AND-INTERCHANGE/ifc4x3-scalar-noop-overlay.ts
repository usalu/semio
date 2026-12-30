export function source(input: string): string {
  const before = `  const language = propertyNumberLocale ?? locale;
  submit(async control => {
    const scalar = editPropertyScalar(property, input, language);
    await runIfcIoSteps(checkIfcValueDomainSteps(ifc4x3Catalog, { kind: "named", name: property.type }, scalar), control, "validate-property-value");
    const value: IfcValue = property.quantity ? scalar : { kind: "typedValue", value: { name: property.type, items: [scalar] } };
    const options = editControl(control);
    const history = source.history ?? await IfcEditHistory.create(source.snapshot, "persistedLocal", options);
    const edit = await history.executeAsync({ mutation: "setEntityValue", id: property.id, index: property.index, path: [], value }, history.revision, options);
    showEdit(current, history, edit);
  });`;
  const after = `  const language = propertyNumberLocale ?? locale;
  const selected = committedEntity;
  submit(async control => {
    let newerInput = false;
    const noteInput = () => { newerInput = true; };
    propertyNumber.addEventListener("input", noteInput);
    try {
      const scalar = editPropertyScalar(property, input, language);
      await runIfcIoSteps(checkIfcValueDomainSteps(ifc4x3Catalog, { kind: "named", name: property.type }, scalar), control, "validate-property-value");
      const value: IfcValue = property.quantity ? scalar : { kind: "typedValue", value: { name: property.type, items: [scalar] } };
      const options = editControl(control);
      const history = source.history ?? await IfcEditHistory.create(source.snapshot, "persistedLocal", options);
      const revision = history.revision;
      const edit = await history.executeAsync({ mutation: "setEntityValue", id: property.id, index: property.index, path: [], value }, revision, options);
      showEdit(current, history, edit);
      if (!edit && !control.signal.aborted && (property.kind === "integer" || property.kind === "real") && !newerInput && model === current && current.source === source && committedEntity === selected && selectedProperty() === property && history.revision === revision && propertyNumber.value === input && (propertyNumberLocale ?? locale) === language) {
        propertyNumber.value = property.value;
        propertyNumberLocale = undefined;
        reconcileUnloadProtection();
      }
    } finally {
      propertyNumber.removeEventListener("input", noteInput);
    }
  });`;
  if (input.split(before).length !== 2) throw Error("IFC4.3 scalar no-op anchor");
  return input.replace(before, () => after);
}
