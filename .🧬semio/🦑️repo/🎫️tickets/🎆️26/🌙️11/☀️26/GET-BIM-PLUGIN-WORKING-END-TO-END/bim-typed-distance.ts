/** 📏 Measures an exported door jamb from the requested end of its straight host axis, in metres. */
export function measuredOpeningV1(model: any, id: string, distance: number, far: boolean, tolerance = 1e-6) {
  const row = model?.openings?.[id], axis = model?.walls?.[row?.host]?.axis?.Line;
  const type = row?.kind?.Door?.door_type, width = row?.width ?? model?.door_types?.[type]?.width;
  const values = [axis?.start?.x, axis?.start?.y, axis?.end?.x, axis?.end?.y, row?.offset, width, distance, tolerance];
  if (!type || values.some(value => typeof value !== "number" || !Number.isFinite(value)) || width <= 0 || distance < 0 || tolerance <= 0) throw Error(`Opening ${id}: unavailable or invalid geometry`);
  const length = Math.hypot(axis.end.x - axis.start.x, axis.end.y - axis.start.y);
  if (length <= 0 || row.offset - width / 2 < -tolerance || row.offset + width / 2 > length + tolerance) throw Error(`Opening ${id}: invalid host or extent`);
  const actual = far ? length - row.offset - width / 2 : row.offset - width / 2;
  if (Math.abs(actual - distance) > tolerance) throw Error(`Opening ${id}: ${far ? "end" : "start"} distance ${actual} m, expected ${distance} m`);
  return { host: row.host as string, start: axis.start, end: axis.end, offset: row.offset as number };
}

/** 🆕 Identifies exactly one newly created opening without assuming generated identifiers. */
export function addedOpeningV1(before: any, after: any): string {
  if (!before?.openings || !after?.openings) throw Error("Native opening inventory unavailable");
  const prior = Object.keys(before.openings), current = Object.keys(after.openings), added = current.filter(id => !Object.hasOwn(before.openings, id));
  if (added.length !== 1 || current.length !== prior.length + 1 || prior.some(id => !Object.hasOwn(after.openings, id))) throw Error("Expected exactly one newly created opening");
  return added[0]!;
}

/** 📍 Identifies the one pre-existing door at a plan point. */
export function doorAtPointV1(model: any, x: number, y: number, tolerance = 1e-5): string {
  const matches = Object.keys(model?.openings ?? {}).filter(id => {
    try {
      const row = model.openings[id], axis = model.walls[row.host].axis.Line;
      if (!row.kind.Door || !Number.isFinite(row.offset)) return false;
      const length = Math.hypot(axis.end.x - axis.start.x, axis.end.y - axis.start.y);
      if (!Number.isFinite(length) || length <= 0 || row.offset < 0 || row.offset > length) return false;
      return Math.hypot(axis.start.x + (axis.end.x - axis.start.x) * row.offset / length - x, axis.start.y + (axis.end.y - axis.start.y) * row.offset / length - y) <= tolerance;
    } catch { return false; }
  });
  if (matches.length !== 1) throw Error(`Expected one door at (${x}, ${y}), found ${matches.length}`);
  return matches[0]!;
}
