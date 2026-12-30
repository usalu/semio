export function source(input: string): string {
  const before = `      const edit = await history.executeAsync({ mutation: "setEntityValue", id: property.id, index: property.index, path: [], value }, revision, options);
      showEdit(current, history, edit);
      if (!edit && !control.signal.aborted`;
  const after = `      const edit = await history.executeAsync({ mutation: "setEntityValue", id: property.id, index: property.index, path: [], value }, revision, options);
      if (edit) showEdit(current, history, edit);
      else updateControls();
      if (!edit && !control.signal.aborted`;
  if (input.split(before).length !== 2) throw Error("property no-op Name anchor");
  return input.replace(before, () => after);
}
