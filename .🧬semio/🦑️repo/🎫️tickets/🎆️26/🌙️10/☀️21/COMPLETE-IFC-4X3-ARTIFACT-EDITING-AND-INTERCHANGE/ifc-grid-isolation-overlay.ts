export function source(input: string): string {
  const replace = (before: string, after: string) => {
    if (input.split(before).length !== 2) throw Error("grid isolation anchor");
    input = input.replace(before, () => after);
  };
  replace(`(placedPreview(owner)?.meshes.length||!owner.placed.meshes.length&&axisCache.framing))return axisCache;`, `(placedPreview(owner)?.meshes.length||!owner.placed.meshes.length&&axisCache.framing||!!owner.isolation&&axisCache.gridBounds.has(owner.isolation.id)))return axisCache;`);
  replace(`return !!(placedPreview(owner)?.meshes.length||!owner.placed.meshes.length&&owner.hasGrid);`, `return !!(placedPreview(owner)?.meshes.length||!owner.placed.meshes.length&&owner.hasGrid||owner.isolation&&owner.entities.get(owner.isolation.id)?.typeName==="IFCGRID");`);
  replace(`  const canIsolate = (!hidden && model?.productMeshes.has(entity.value)) || model?.spatial?.childrenById.has(entity.value);`, `  const canIsolate = (!hidden && (model?.productMeshes.has(entity.value) || selected?.typeName === "IFCGRID" && !!model && activeAxis(model)?.gridBounds.has(entity.value))) || model?.spatial?.childrenById.has(entity.value);`);
  replace(`    const children = current.spatial?.childrenById;
    const selected = new Set([id]);`, `    const grid = current.entities.get(id)?.typeName === "IFCGRID" && !current.visibility?.hidden.has(id) ? activeAxis(current)?.gridBounds.get(id) : undefined;
    if (grid) {
      control.signal.throwIfAborted();
      const min: Point = [...grid.min], max: Point = [...grid.max];
      const center = min.map((value, axis) => value / 2 + max[axis]! / 2) as Point;
      const radius = Math.hypot(...max.map((value, axis) => value / 2 - min[axis]! / 2));
      if (!Number.isFinite(radius) || !(radius > 0) || !center.every(Number.isFinite)) throw new Error("visibility.empty-selection");
      return { ...visible, meshes: [], meshBounds: new Map(), productBounds: new Map(), textures: new Map(), bounds: { min, max }, center, radius, work: 0 };
    }
    const children = current.spatial?.childrenById;
    const selected = new Set([id]);`);
  replace(`const axes = activeAxis(current), framing = view.work > 0 && view.meshes.length ? view : hasVisibleAxis(current, axes) ? axes?.framing : undefined;`, `const axes = activeAxis(current), gridIsolation = !!current.isolation && current.entities.get(current.isolation.id)?.typeName === "IFCGRID";
  const framing = view.work > 0 && view.meshes.length || gridIsolation && hasVisibleAxis(current, axes) ? view : hasVisibleAxis(current, axes) ? axes?.framing : undefined;`);
  return input;
}
