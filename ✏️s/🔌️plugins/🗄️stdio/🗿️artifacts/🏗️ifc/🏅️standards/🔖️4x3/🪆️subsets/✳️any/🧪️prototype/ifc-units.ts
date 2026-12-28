import type { IfcEntity } from "../🧬️schema/📸️snapshot/🟦️.ts";
import { ifcCheckpoint, type IfcIoControl } from "../🚪️io/control.ts";
import { declaredField } from "./model-fields.ts";

const prefixes = new Map([
  ["EXA", "E"], ["PETA", "P"], ["TERA", "T"], ["GIGA", "G"], ["MEGA", "M"], ["KILO", "k"], ["HECTO", "h"],
  ["DECA", "da"], ["DECI", "d"], ["CENTI", "c"], ["MILLI", "m"], ["MICRO", "µ"], ["NANO", "n"], ["PICO", "p"], ["FEMTO", "f"], ["ATTO", "a"],
]);
const symbols = new Map([
  ["METRE", "m"], ["SQUARE_METRE", "m²"], ["CUBIC_METRE", "m³"], ["GRAM", "g"], ["SECOND", "s"], ["RADIAN", "rad"],
  ["STERADIAN", "sr"], ["HERTZ", "Hz"], ["NEWTON", "N"], ["PASCAL", "Pa"], ["JOULE", "J"], ["WATT", "W"],
  ["AMPERE", "A"], ["VOLT", "V"], ["OHM", "Ω"], ["KELVIN", "K"], ["DEGREE_CELSIUS", "°C"],
  ["MOLE", "mol"], ["CANDELA", "cd"], ["LUMEN", "lm"], ["LUX", "lx"],
]);

/** 📏 Display the unit recorded in the native IFC without converting its numeric value. */
export function ifcUnitLabel(entity?: IfcEntity): string | undefined {
  if (!entity || entity.complex?.length) return;
  const name = declaredField(entity, "NAME").value;
  if (entity.name === "IFCSIUNIT" && name?.kind === "enum") {
    const symbol = symbols.get(name.value);
    const prefix = declaredField(entity, "PREFIX").value;
    if (prefix?.kind === "unset") return symbol ?? name.value;
    if (prefix?.kind === "enum") {
      const prefixSymbol = prefixes.get(prefix.value);
      return symbol && prefixSymbol ? prefixSymbol + symbol : prefix.value + " " + name.value;
    }
  }
  if ((entity.name === "IFCCONVERSIONBASEDUNIT" || entity.name === "IFCCONVERSIONBASEDUNITWITHOFFSET" ||
      entity.name === "IFCCONTEXTDEPENDENTUNIT") && name?.kind === "string") return name.value || undefined;
  if (entity.name === "IFCDERIVEDUNIT") {
    const description = declaredField(entity, "USERDEFINEDTYPE").value;
    if (description?.kind === "string") return description.value || undefined;
  }
}

/** 🏗️ Resolve unique project unit labels by their IFC unit-type enumeration. */
export async function ifcProjectUnitLabels(
  records: ReadonlyMap<bigint, IfcEntity>, project: IfcEntity | undefined, control: IfcIoControl,
): Promise<ReadonlyMap<string, string>> {
  const result = new Map<string, string>();
  if (project?.name !== "IFCPROJECT" || project.complex?.length) return result;
  const assignmentId = declaredField(project, "UNITSINCONTEXT").value;
  const assignment = assignmentId?.kind === "reference" ? records.get(assignmentId.value) : undefined;
  if (assignment?.name !== "IFCUNITASSIGNMENT" || assignment.complex?.length) return result;
  const members = declaredField(assignment, "UNITS").value;
  if (members?.kind !== "aggregate") return result;
  const observed = new Set<string>();
  for (const [index, item] of members.value.entries()) {
    if (index && index % 1024 === 0) await ifcCheckpoint(control, "property-unit-assignment", index, members.value.length);
    const unit = item.kind === "reference" ? records.get(item.value) : undefined;
    if (!unit || unit.complex?.length) continue;
    const type = declaredField(unit, "UNITTYPE").value;
    if (type?.kind !== "enum") continue;
    const label = ifcUnitLabel(unit);
    if (observed.has(type.value)) result.delete(type.value);
    else if (label) result.set(type.value, label);
    observed.add(type.value);
  }
  control.signal?.throwIfAborted();
  return result;
}
