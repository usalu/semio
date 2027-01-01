/** 🎨 Resolves only explicitly selected OBJ companions without filesystem or network access. */
import { ModelFault } from "./🟦️.ts";
import { isObjCompanionPathV1 } from "./📎️obj-source.ts";
import { textureFileEncodingV1 } from "./🖼️texture-encoding.ts";

export type ObjSelectedFile = Readonly<{ name: string; bytes: Uint8Array }>;
export type ObjMaterial = Readonly<{ baseColor: readonly [number, number, number, number]; emissive?: readonly [number, number, number]; image?: Readonly<{ bytes: Uint8Array; mediaType: "image/png" | "image/jpeg"; path: string; clamp?: boolean }> }>;
export type ObjMaterialSet = Readonly<{ primary: Uint8Array; materials: ReadonlyMap<string, ObjMaterial> }>;

type MutableMaterial = { rgb: [number, number, number]; alpha: number; emissive?: [number, number, number]; image?: ObjMaterial["image"]; seen: Set<string> };
const bad = (detail?: string): never => { throw new ModelFault("malformed", detail); };
const missing = (detail: string): never => { throw new ModelFault("external", detail); };
const path = (value: string): string => {
  if (!isObjCompanionPathV1(value)) bad(value);
  return value;
};
const relative = (base: string, value: string): string => path(base.slice(0, base.lastIndexOf("/") + 1) + path(value));
const text = (bytes: Uint8Array): string => {
  if (bytes.includes(0)) return bad();
  try { return new TextDecoder("utf-8", { fatal: true }).decode(bytes); } catch { return bad(); }
};
const scalar = (value: string | undefined, minimum: number, maximum: number): number => {
  if (value === undefined || !/^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/u.test(value)) return bad();
  const number = Number(value);
  if (!Number.isFinite(number) || number < minimum || number > maximum) return bad();
  return number;
};
const rgb = (value: string, key: string): [number, number, number] => {
  const parts = value.split(/\s+/u);
  if (parts.length !== 3) return bad(key);
  return [scalar(parts[0], 0, 1), scalar(parts[1], 0, 1), scalar(parts[2], 0, 1)];
};
const numericMaterialFields = new Set(["Kd", "Ka", "Ks", "Ke", "d", "Tr", "Ns", "Ni", "illum", "Tf"]);
const picture = (name: string, bytes: Uint8Array): ObjMaterial["image"] => {
  const mediaType = textureFileEncodingV1(bytes);
  if (!mediaType || !(mediaType === "image/png" ? /\.png$/iu : /\.jpe?g$/iu).test(name)) return bad(name);
  return { bytes, mediaType, path: name };
};

/** 📄 Walks physical lines in bounded batches using the converter's continuation and comment rules. */
function* statements(source: string, start: number, span: number): Generator<number | readonly [string, string], void, void> {
  let held = "", count = 0;
  for (let from = 0; from < source.length;) {
    let end = source.indexOf("\n", from);
    if (end < 0) end = source.length;
    let line = source.slice(from, end);
    if (line.endsWith("\r")) line = line.slice(0, -1);
    from = end + 1;
    if (++count % 2048 === 0) yield start + span * Math.min(1, from / source.length);
    if (line.endsWith("\\")) { held += line.slice(0, -1) + " "; continue; }
    const whole = held + line;
    held = "";
    const hash = whole.indexOf("#");
    const trimmed = (hash < 0 ? whole : whole.slice(0, hash)).trim();
    if (!trimmed) continue;
    const at = trimmed.search(/\s/u);
    yield at < 0 ? [trimmed, ""] : [trimmed.slice(0, at), trimmed.slice(at + 1).trim()];
  }
  if (held.trim() && !held.trimStart().startsWith("#")) bad();
}

/** 🧭 Validates the selected resource graph and yields progress until all named materials resolve. */
export function* resolveObjMaterialsV1(files: readonly ObjSelectedFile[], maximumBytes: number): Generator<number, ObjMaterialSet, void> {
  if (!Number.isSafeInteger(maximumBytes) || maximumBytes < 0 || files.length === 0 || files.length > 64) throw new ModelFault("too-large");
  const selected = new Map<string, Uint8Array>();
  let total = 0, primaryName: string | undefined;
  for (const file of files) {
    const name = path(file.name);
    if (selected.has(name)) bad(name);
    total += file.bytes.byteLength + new TextEncoder().encode(name).byteLength;
    if (total > maximumBytes) throw new ModelFault("too-large");
    selected.set(name, file.bytes);
    if (/\.obj$/iu.test(name)) { if (primaryName !== undefined) bad(name); primaryName = name; }
  }
  if (primaryName === undefined) return bad();
  const primary = selected.get(primaryName)!;
  const used = new Set([primaryName]);
  const names = new Set<string>();
  let library: string | undefined;
  for (const statement of statements(text(primary), 0, 0.4)) {
    if (typeof statement === "number") { yield statement; continue; }
    const [key, value] = statement;
    if (key === "mtllib") {
      if (!value || library !== undefined) bad(value);
      library = relative(primaryName, value);
      if (!/\.mtl$/iu.test(library)) bad(library);
    } else if (key === "usemtl") { if (!value) bad(); names.add(value); }
  }
  const result = new Map<string, ObjMaterial>();
  if (library !== undefined) {
    const bytes = selected.get(library);
    if (bytes === undefined) return missing(library);
    used.add(library);
    const parsed = new Map<string, MutableMaterial>();
    let current: MutableMaterial | undefined;
    for (const statement of statements(text(bytes), 0.4, 0.5)) {
      if (typeof statement === "number") { yield statement; continue; }
      const [key, value] = statement;
      if (key === "newmtl") {
        if (!value || parsed.has(value)) bad(value);
        current = { rgb: [1, 1, 1], alpha: 1, seen: new Set() };
        parsed.set(value, current);
      } else {
        if (current === undefined || (key !== "map_Kd" && !numericMaterialFields.has(key))) return bad(key);
        const field = key === "Tr" ? "d" : key;
        if (current.seen.has(field)) bad(key);
        current.seen.add(field);
        if (key === "map_Kd") {
          const option = /^-clamp\s+(on|off)\s+(.+)$/u.exec(value);
          const name = option ? option[2]! : value;
          if (!name || name.startsWith("-")) bad(value);
          const imagePath = relative(library, name), imageBytes = selected.get(imagePath);
          if (imageBytes === undefined) return missing(imagePath);
          current.image = { ...picture(imagePath, imageBytes)!, ...(option && { clamp: option[1] === "on" }) };
          used.add(imagePath);
        } else if (key === "d" || key === "Tr") {
          const n = scalar(value, 0, 1);
          current.alpha = key === "Tr" ? 1 - n : n;
        } else if (key === "Ns") scalar(value, 0, 1000);
        else if (key === "Ni") scalar(value, 0.001, 10);
        else if (key === "illum") {
          if (!/^\d+$/u.test(value) || Number(value) > 10) bad(key);
        } else {
          const color = rgb(value, key);
          if (key === "Kd") current.rgb = color;
          else if (key === "Ke") current.emissive = color;
        }
      }
    }
    for (const [name, material] of parsed) result.set(name, { baseColor: [...material.rgb, material.alpha], ...(material.emissive && { emissive: material.emissive }), ...(material.image === undefined ? {} : { image: material.image }) });
  }
  for (const name of names) if (!result.has(name)) missing(name);
  for (const name of selected.keys()) if (!used.has(name)) bad(name);
  yield 1;
  return { primary, materials: result };
}
