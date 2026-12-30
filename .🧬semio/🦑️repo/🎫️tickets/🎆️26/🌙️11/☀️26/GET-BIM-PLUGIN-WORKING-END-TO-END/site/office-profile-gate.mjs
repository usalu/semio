import { isDeepStrictEqual } from "node:util";

const keys = value => value && typeof value === "object" && !Array.isArray(value) ? Object.keys(value).sort() : [];
const near = (a, b, tolerance) => typeof a === "number" && Number.isFinite(a) && Math.abs(a - b) <= tolerance;
const sameGeometry = (a, b, tolerance) => {
  if (typeof a === "number" || typeof b === "number") return near(a, b, tolerance);
  if (a === null || b === null || typeof a !== "object" || typeof b !== "object") return a === b;
  if (Array.isArray(a) || Array.isArray(b)) return Array.isArray(a) && Array.isArray(b) && a.length === b.length && a.every((value, index) => sameGeometry(value, b[index], tolerance));
  const left = keys(a), right = keys(b); return isDeepStrictEqual(left, right) && left.every(key => sameGeometry(a[key], b[key], tolerance));
};

export function officeProfileFailures({ spec, source, reopened, saved, ifc }) {
  const failures = [], sourceIds = keys(source?.beams);
  if (!spec || !Array.isArray(spec.targets) || spec.targets.length !== 2 || !Number.isSafeInteger(spec.beamCount) || spec.beamCount < 1) return ["missing Office source or target specification"];
  if (sourceIds.length !== spec.beamCount) failures.push("source Office beam count differs from the fixture");
  for (const [label, model] of [["source", source], ["reopened", reopened], ["saved", saved]]) {
    if (!isDeepStrictEqual(keys(model?.beams), sourceIds)) failures.push(label + " beam identities or count changed");
    for (const id of spec.targets) {
      const beam = model?.beams?.[id], type = model?.beam_types?.[spec.beamType];
      if (!beam || beam.beam_type !== spec.beamType || type?.profile?.Family?.family !== spec.family || !model?.families?.[spec.family]) failures.push(label + " lost family binding for " + id);
      if (beam && source?.beams?.[id] && (!beam.axis || !source.beams[id].axis || !sameGeometry(beam.axis, source.beams[id].axis, spec.tolerance))) failures.push(label + " axis changed for " + id);
    }
  }
  if (ifc?.version !== "0.8.4.post1") failures.push("pinned IFC reader evidence missing");
  for (const [label, stage] of [["export", ifc?.first], ["saved IFC", ifc?.saved]]) {
    if (!Array.isArray(stage?.tags) || !isDeepStrictEqual([...stage.tags].sort(), sourceIds) || !isDeepStrictEqual(keys(stage?.guids), sourceIds)) failures.push(label + " beam identities or count changed");
    for (const id of spec.targets) {
      const beam = stage?.targets?.[id];
      if (!beam || beam.type !== spec.beamType || beam.profileKind !== "Family" || beam.family !== spec.family || typeof beam.guid !== "string" || beam.guid !== stage?.guids?.[id]) { failures.push(label + " family identity missing for " + id); continue; }
      const section = Array.isArray(beam.section) && Array.isArray(spec.section) && spec.section.every(([y, z]) => beam.section.some(point => Array.isArray(point) && near(point[0], y, spec.tolerance) && near(point[1], z, spec.tolerance)));
      if (!near(beam.volume, spec.volume, spec.tolerance) || !Array.isArray(beam.extents) || beam.extents.length !== 3 || !beam.extents.every((value, index) => near(value, spec.extents[index], spec.tolerance)) || !section || beam.watertight !== true) failures.push(label + " profile geometry changed for " + id);
    }
  }
  if (ifc?.first?.guids && ifc?.saved?.guids && !isDeepStrictEqual(ifc.first.guids, ifc.saved.guids)) failures.push("IFC beam GlobalIds changed on save");
  return failures;
}
