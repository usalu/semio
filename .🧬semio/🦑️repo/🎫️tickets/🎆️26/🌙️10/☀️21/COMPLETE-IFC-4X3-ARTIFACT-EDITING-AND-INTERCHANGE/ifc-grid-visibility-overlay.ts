export function source(input: string): string {
  const replace = (before: string, after: string) => {
    if (input.split(before).length !== 2) throw Error("grid visibility anchor");
    input = input.replace(before, () => after);
  };
  replace(`async function applyModelVisibility(view: Preview, products: Model["productMeshes"], requested: ReadonlySet<string> | undefined, control: OperationControl)`, `async function applyModelVisibility(view: Preview, products: Model["productMeshes"], entities: Model["entities"], requested: ReadonlySet<string> | undefined, control: OperationControl)`);
  replace(`for (const id of requested) if (products.has(id)) hidden.add(id);`, `for (const id of requested) if (products.has(id) || entities.get(id)?.typeName === "IFCGRID") hidden.add(id);`);
  replace(`applyModelVisibility(current.placed, current.productMeshes, requested, control)`, `applyModelVisibility(current.placed, current.productMeshes, current.entities, requested, control)`);
  replace(`applyModelVisibility(view, products, current.visibility?.hidden, control)`, `applyModelVisibility(view, products, current.entities, current.visibility?.hidden, control)`);
  replace(`applyModelVisibility(preview.view, preview.products, current.visibility?.hidden, control)`, `applyModelVisibility(preview.view, preview.products, structure?.entities ?? current.entities, current.visibility?.hidden, control)`);
  replace(`|| !model.productMeshes.has(entity.value);`, `|| !(model.productMeshes.has(entity.value) || selected?.typeName === "IFCGRID");`);
  replace(`function referenceAxesAvailable(owner:Model):boolean {`, `function hasVisibleAxis(owner: Model, axis: typeof axisCache): boolean {
  return !!axis?.lines.some(line => axisProductVisible(owner, String(line.productId)));
}
function referenceAxesAvailable(owner:Model):boolean {`);
  replace(`activeAxis(model)?.framing ? "gridReady" : "empty"`, `hasVisibleAxis(model, activeAxis(model)) ? "gridReady" : "empty"`);
  replace(`const axes = activeAxis(current), framing = view.work > 0 && view.meshes.length ? view : axes?.framing;`, `const axes = activeAxis(current), framing = view.work > 0 && view.meshes.length ? view : hasVisibleAxis(current, axes) ? axes?.framing : undefined;`);
  replace(`projection: ReturnType<typeof previewProjection>; gridTargets:readonly ReferenceGridMeasureTarget[]; pickIndex?: PreviewPickIndex;`, `projection: ReturnType<typeof previewProjection>; gridTargets:readonly ReferenceGridMeasureTarget[]; visibleAxisLines: number; pickIndex?: PreviewPickIndex;`);
  replace(`    const gridTargets:ReferenceGridMeasureTarget[]=[];`, `    const gridTargets:ReferenceGridMeasureTarget[]=[];
    let visibleAxisLines = 0;`);
  replace(`          if(!start.every(Number.isFinite)||!end.every(Number.isFinite))continue;
          const grid=line.kind==="grid";`, `          if(!start.every(Number.isFinite)||!end.every(Number.isFinite))continue;
          visibleAxisLines++;
          const grid=line.kind==="grid";`);
  replace(`projection, gridTargets, pickIndex };`, `projection, gridTargets, visibleAxisLines, pickIndex };`);
  replace(`!shown.faces.length&&!shown.input.axis?.framing;`, `!shown.faces.length && !shown.visibleAxisLines;`);
  return input;
}
