/** 🚪️ Checks browser-visible gbXML receipt, door geometry and persisted door identity. */
import fixture from "./gbxml-opening-observation.json" with {type: "json"};

const record = (value: unknown) => value && typeof value === "object" ? value as Record<string, unknown> : {};
const close = (a: unknown, b: number) => typeof a === "number" && Math.abs(a - b) < 1e-8;

export function openingReceipt(text: string, locale: "en" | "de", expectedOmissions?: number, expectedConversions?: number): boolean {
  const match = new RegExp(fixture.headings[locale], "u").exec(text.replace(/\s+/gu, " "));
  if (!match) return false;
  const total = Number(match[1]);
  const openings = Number(match[2]);
  const omissions = Number(match[3]);
  const conversions = Number(match[4]);
  return [total, openings, omissions, conversions].every(Number.isSafeInteger) && total >= openings && openings >= omissions + conversions &&
    (expectedOmissions === undefined || omissions === expectedOmissions) && (expectedConversions === undefined || conversions === expectedConversions);
}

export function observedDoorPreview(meshes: unknown, instances: unknown, selection?: unknown): string | null {
  if (!Array.isArray(meshes) || !Array.isArray(instances)) return null;
  const doors = instances.map(record).filter(row => row.objectKind === fixture.doorKind && row.label === fixture.doorName);
  if (doors.length !== 1) return null;
  const item = doors[0]!;
  if (typeof item.id !== "string" || typeof item.meshId !== "string" || !item.meshId.startsWith(fixture.meshPrefix) || item.disabled === true || item.interactionGranularityId !== fixture.doorKind) return null;
  const id = new RegExp(fixture.worldIdPattern, "u").exec(item.id)?.[1];
  if (!id || Number(id) > 0xffffffff) return null;
  if (selection !== undefined) {
    const ids = record(selection).selectedIds;
    if (!Array.isArray(ids) || ids.length !== 1 || ids[0] !== item.id) return null;
  }
  const matchingMeshes = meshes.map(record).filter(mesh => mesh.id === item.meshId);
  if (matchingMeshes.length !== 1) return null;
  const points = record(matchingMeshes[0]!.data).positions;
  if (!Array.isArray(points) || !points.length || points.length % 9 !== 0 || !points.every(Number.isFinite)) return null;
  let area = 0;
  for (let i = 0; i < points.length; i += 9) {
    const [ax, ay, az, bx, by, bz, cx, cy, cz] = points.slice(i, i + 9) as [number, number, number, number, number, number, number, number, number];
    const ux = bx - ax, uy = by - ay, uz = bz - az, vx = cx - ax, vy = cy - ay, vz = cz - az;
    area += Math.hypot(uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx) / 2;
  }
  return Math.abs(area - fixture.doorAreaM2) < 1e-5 ? id : null;
}

function importedDoor(document: unknown, id: string): Record<string, unknown> | null {
  const doors = record(record(document).model).doors;
  if (!Array.isArray(doors)) return null;
  const matches = doors.map(record).filter(door => door.name === fixture.doorName && door.id === Number(id));
  return matches.length === 1 ? matches[0]! : null;
}

export function retainsImportedDoor(document: unknown, id: string): boolean {
  const door = importedDoor(document, id);
  if (!door) return false;
  const ring = door.vertices_m;
  return close(door.area_m2, fixture.doorAreaM2) && Array.isArray(ring) && ring.length === fixture.ringM.length &&
    fixture.ringM.every(point => ring.some(vertex => Array.isArray(vertex) && vertex.length === 3 && point.every((coordinate, axis) => close(vertex[axis], coordinate))));
}

export function sameImportedDoor(before: unknown, after: unknown, id: string): boolean {
  if (!retainsImportedDoor(before, id) || !retainsImportedDoor(after, id)) return false;
  const previous = importedDoor(before, id)!;
  const reopened = importedDoor(after, id)!;
  const fields = ["id", "name", "surface_id", "construction_id", "area_m2", "height_m", "sill_height_m"];
  return fields.every(field => Object.hasOwn(previous, field) && previous[field] === reopened[field]) &&
    JSON.stringify(previous.vertices_m) === JSON.stringify(reopened.vertices_m);
}

export function withOmittedGbxmlOpening(xml: string): string {
  const close = "</Opening>";
  if (!xml.includes(close)) throw Error("Missing gbXML opening anchor");
  const {id, kind, name} = fixture.omittedOpening;
  return xml.replace(close, `${close}<Opening id="${id}" openingType="${kind}"><Name>${name}</Name></Opening>`);
}


export type ConvertedGbxmlDoor = Readonly<{id: string; originalKind: string; kind: string; windowType: string; originalName: string; name: string}>;

export function withConvertedGbxmlDoor(xml: string, door: ConvertedGbxmlDoor): string {
  const opening = (kind: string, name: string) => `<Opening id="${door.id}" openingType="${kind}" windowTypeIdRef="${door.windowType}"><Name>${name}</Name>`;
  const original = opening(door.originalKind, door.originalName);
  if (!xml.includes(original)) throw Error("Missing glazed gbXML opening anchor");
  return xml.replace(original, opening(door.kind, door.name));
}
