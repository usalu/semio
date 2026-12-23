/** 🧩️ Canvas-2d layer records kept per arrived chunk, so a repaint parses and splits only the chunks that changed.
 *
 * @see {@link ../🟦️.ts | the lane tables}
 */

export type Canvas2dLayerRecord = { readonly [field: string]: unknown; readonly id?: unknown };

export type LayerElement = { readonly text: string; readonly id: string; readonly replaces: boolean };

/** 🔎️ The top-level record texts of a JSON array text with their raw `id` and whether they replace, `undefined` when it is not one well-nested array. */
export function layerElements(text: string): readonly LayerElement[] | undefined {
  if (!text.startsWith("[") || !text.endsWith("]")) return undefined;
  const found: LayerElement[] = [];
  let depth = 0, start = 1, id = "", replaces = false, stringStart = 0, string = false, candidate = "";
  let key: string | undefined;
  const push = (end: number) => found.push({ text: text.slice(start, end), id, replaces });
  for (let at = 0; at < text.length; at += 1) {
    const byte = text[at]!;
    if (string) {
      if (byte === "\\") at += 1;
      else if (byte === '"') {
        string = false;
        if (depth === 2) {
          const value = text.slice(stringStart, at);
          if (key === undefined) candidate = value;
          else if (key === "id") id = value;
        }
      }
    } else if (byte === '"') { string = true; stringStart = at + 1; }
    else if (byte === "{" || byte === "[") depth += 1;
    else if (byte === "}" || byte === "]") {
      depth -= 1;
      if (depth < 0 || (depth === 0 && at + 1 !== text.length)) return undefined;
      if (depth === 0 && text.slice(start, at).trim()) push(at);
    } else if (byte === ":" && depth === 2) key = candidate;
    else if (byte === "," && depth === 2) key = undefined;
    else if (byte === "," && depth === 1) { push(at); start = at + 1; id = ""; replaces = false; key = undefined; }
    else if (byte === "t" && depth === 2 && key === "replaces") replaces = true;
  }
  return depth === 0 && !string ? found : undefined;
}

type Chunk = { readonly body: string; readonly records: readonly Canvas2dLayerRecord[]; elements?: readonly LayerElement[] };

const CHUNK_CACHE_ENTRIES = 1024;
const PICTURE_CACHE_ENTRIES = 64;
const PICTURE_TOKEN = "canvas2d:picture:";
/** 🎯️ The record naming the selection: not painted, and kept behind the meta record so that one is found first. */
const SELECTION_RECORD_ID = "meta:selection";
let pictureSerial = 0;
const chunkCache = new Map<string, Chunk>();
const pictureChunks = new Map<string, readonly Chunk[]>();
const pictureRecords = new Map<string, readonly Canvas2dLayerRecord[]>();

function remember<V>(cache: Map<string, V>, key: string, value: V, entries: number): V {
  cache.delete(key);
  cache.set(key, value);
  while (cache.size > entries) cache.delete(cache.keys().next().value!);
  return value;
}

function chunkOf(text: string): Chunk | undefined {
  const held = chunkCache.get(text);
  if (held) return remember(chunkCache, text, held, CHUNK_CACHE_ENTRIES);
  const body = text.trim().replace(/^\[|^,/, "").replace(/\]$/, "").replace(/,$/, "");
  try {
    return remember(chunkCache, text, { body, records: JSON.parse(`[${body}]`) as Canvas2dLayerRecord[] }, CHUNK_CACHE_ENTRIES);
  } catch {
    return undefined;
  }
}

/** 📥️ Takes the arrived chunks of the layer lane text `text`, parsing the ones not seen before; chunks that are not whole records are left to a parse of `text`. */
export function rememberCanvas2dLayerChunks(text: string, chunks: readonly string[]): void {
  const parsed: Chunk[] = [];
  for (const chunk of chunks) {
    const next = chunkOf(chunk);
    if (!next) return;
    parsed.push(next);
  }
  remember(pictureChunks, text, parsed, PICTURE_CACHE_ENTRIES);
  remember(pictureRecords, text, parsed.flatMap((chunk) => chunk.records), PICTURE_CACHE_ENTRIES);
}

/** 📚️ The records of a layer picture: the ones assembled from its chunks, else a parse of `json`; anything but an array is empty. */
export function canvas2dLayerRecords(json: string): readonly Canvas2dLayerRecord[] {
  const held = pictureRecords.get(json);
  if (held) return remember(pictureRecords, json, held, PICTURE_CACHE_ENTRIES);
  if (json.startsWith(PICTURE_TOKEN)) return [];
  let parsed: unknown;
  try {
    parsed = JSON.parse(json);
  } catch {
    parsed = [];
  }
  return remember(pictureRecords, json, Array.isArray(parsed) ? (parsed as Canvas2dLayerRecord[]) : [], PICTURE_CACHE_ENTRIES);
}

let lastBase: { readonly text: string; readonly chunk: Chunk } | undefined;

function baseChunks(base: string): readonly Chunk[] | undefined {
  const known = pictureChunks.get(base);
  if (known) return known;
  if (lastBase?.text !== base) {
    const elements = layerElements(base.trim());
    if (!elements) return undefined;
    lastBase = { text: base, chunk: { body: elements.map((element) => element.text).join(","), records: canvas2dLayerRecords(base), elements } };
  }
  return [lastBase.chunk];
}

/** 🔁️ `base` with every overlay record that says `"replaces":true` standing in for all base records of its id, at the place of the first one; `undefined` when nothing replaces. Only chunks holding a replaced id are split. */
function replaceLayers(base: string, overlay: string): string | undefined {
  if (!overlay.includes('"replaces"')) return undefined;
  const over = layerElements(overlay.trim());
  if (!over?.some((element) => element.replaces && element.id)) return undefined;
  const under = baseChunks(base);
  if (!under) return undefined;
  const overRecords = canvas2dLayerRecords(overlay);
  const replacements = new Map<string, { placed: boolean; readonly at: number[] }>();
  over.forEach((element, at) => {
    if (!element.replaces || !element.id) return;
    const entry = replacements.get(element.id) ?? { placed: false, at: [] };
    entry.at.push(at);
    replacements.set(element.id, entry);
  });
  const texts: string[] = [];
  const records: Canvas2dLayerRecord[] = [];
  const take = (at: number) => { texts.push(over[at]!.text); records.push(overRecords[at]!); };
  for (const chunk of under) {
    if (!chunk.records.some((record) => typeof record.id === "string" && replacements.has(record.id))) {
      if (chunk.body) texts.push(chunk.body);
      for (const record of chunk.records) records.push(record);
      continue;
    }
    chunk.elements ??= layerElements(`[${chunk.body}]`);
    chunk.elements!.forEach((element, index) => {
      const entry = replacements.get(element.id);
      if (!entry) { texts.push(element.text); records.push(chunk.records[index]!); }
      else if (!entry.placed) { entry.placed = true; entry.at.forEach(take); }
    });
  }
  over.forEach((element, at) => { if (!element.replaces || !element.id || !replacements.get(element.id)!.placed) take(at); });
  const folded = `[${texts.join(",")}]`;
  remember(pictureRecords, folded, records, PICTURE_CACHE_ENTRIES);
  return folded;
}

/** 🫧️ The structure layers with the overlay layers appended on top (base first), as one JSON array — spliced as text so no number or key is reformatted; a missing, empty or malformed overlay leaves `layers` untouched. The twin of the Rust `Canvas2dScene::folded_layers_json`, pinned by `foldedLayers` in the canvas-2d lane fixture. */
export function canvas2dFoldedLayersJson(layers: string, overlay: string | null | undefined): string {
  if (layers.startsWith(PICTURE_TOKEN)) return overlay ? foldPicture(layers, overlay) : layers;
  const replaced = overlay ? replaceLayers(layers, overlay) : undefined;
  if (replaced !== undefined) return replaced;
  const items = overlay?.trim().match(/^\[([\s\S]*)\]$/)?.[1]?.trim();
  const head = layers.trim().match(/^\[([\s\S]*)\]$/)?.[1]?.trim();
  if (!items || head === undefined) return layers;
  const folded = head ? `[${head},${items}]` : `[${items}]`;
  const under = pictureRecords.get(layers);
  if (under) remember(pictureRecords, folded, [...under, ...canvas2dLayerRecords(overlay!)], PICTURE_CACHE_ENTRIES);
  return folded;
}

/** 🗺️ One entry of a manifest layer lane: a chunk of records by name, its content reference and record count. */
export type Canvas2dChunkEntry = { readonly id: string; readonly content: string; readonly records: number };

/** 🔎️ The entries of a manifest layer lane, `undefined` for a lane that carries records. */
export function canvas2dManifestEntries(lane: string): readonly Canvas2dChunkEntry[] | undefined {
  if (!lane.startsWith('[{"id":"chunk:')) return undefined;
  const entries = canvas2dLayerRecords(lane) as unknown as readonly Canvas2dChunkEntry[];
  return entries.every((entry) => typeof entry.id === "string" && typeof entry.content === "string") ? entries : undefined;
}

const shownPictures = new WeakMap<object, { readonly signature: string; readonly layersJson: string }>();

/** 🧩️ The picture of a manifest from the chunk bodies that arrived. A chunk still loading shows the records `held` under
 * its name, or nothing yet. `layersJson` is a name for {@link canvas2dLayerRecords}, never the picture's text; it stays
 * the same while nothing new arrived. `missing` counts the chunks not yet current. */
export function canvas2dManifestPicture(entries: readonly Canvas2dChunkEntry[], contents: ReadonlyMap<string, unknown> | undefined, held: Map<string, readonly Canvas2dLayerRecord[]>): { readonly layersJson: string; readonly missing: number } {
  let missing = 0;
  let signature = "";
  const parts = entries.map((entry) => {
    const arrived = contents?.get(entry.content);
    if (Array.isArray(arrived)) {
      held.set(entry.id, arrived as Canvas2dLayerRecord[]);
      signature += `${entry.content};`;
      return arrived as Canvas2dLayerRecord[];
    }
    missing += 1;
    const stale = held.get(entry.id);
    signature += stale ? `~${entry.id};` : ";";
    return stale ?? [];
  });
  const names = new Set(entries.map((entry) => entry.id));
  for (const name of held.keys()) if (!names.has(name)) held.delete(name);
  const last = shownPictures.get(held);
  if (last?.signature === signature && pictureRecords.has(last.layersJson)) return { layersJson: last.layersJson, missing };
  const layersJson = `${PICTURE_TOKEN}${(pictureSerial += 1)}`;
  remember(pictureRecords, layersJson, parts.flat(), PICTURE_CACHE_ENTRIES);
  shownPictures.set(held, { signature, layersJson });
  return { layersJson, missing };
}

const foldedPictures = new Map<string, string>();

function moved(record: Canvas2dLayerRecord, matrix: readonly number[]): Canvas2dLayerRecord {
  const [a, b, c, d, e, f] = matrix as [number, number, number, number, number, number];
  const [g, h, i, j, k, l] = record["transform"] as [number, number, number, number, number, number];
  return { ...record, transform: [a * g + c * h, b * g + d * h, a * i + c * j, b * i + d * j, a * k + c * l + e, b * k + d * l + f] };
}

/** 🫧️ An assembled picture with its overlay: replacing records take their place, a `move` record transforms every record
 * of the ids or groups it names, the rest is appended. */
function foldPicture(base: string, overlay: string): string {
  const key = `${base}\n${overlay}`;
  const known = foldedPictures.get(key);
  if (known && pictureRecords.has(known)) return known;
  const over = canvas2dLayerRecords(overlay);
  const replacements = new Map<string, Canvas2dLayerRecord[]>();
  const moves: { readonly ids: ReadonlySet<string>; readonly matrix: readonly number[] }[] = [];
  const appended: Canvas2dLayerRecord[] = [];
  for (const record of over) {
    if (record["role"] === "move") moves.push({ ids: new Set(record["ids"] as string[]), matrix: record["matrix"] as number[] });
    else if (record["replaces"] === true && typeof record.id === "string") replacements.set(record.id, [...(replacements.get(record.id) ?? []), record]);
    else appended.push(record);
  }
  const placed = new Set<string>();
  const trailing: Canvas2dLayerRecord[] = [];
  const records: Canvas2dLayerRecord[] = [];
  for (const record of canvas2dLayerRecords(base)) {
    const id = typeof record.id === "string" ? record.id : "";
    if (id === SELECTION_RECORD_ID) { trailing.push(record); continue; }
    const replacement = replacements.get(id);
    if (replacement) {
      if (!placed.has(id)) records.push(...replacement);
      placed.add(id);
      continue;
    }
    const groups = (record["groups"] ?? []) as readonly { readonly id?: string }[];
    const move = Array.isArray(record["transform"]) ? moves.find(({ ids }) => ids.has(id) || groups.some((group) => ids.has(group.id ?? ""))) : undefined;
    records.push(move ? moved(record, move.matrix) : record);
  }
  for (const [id, replacement] of replacements) if (!placed.has(id)) records.push(...replacement);
  const layersJson = `${PICTURE_TOKEN}${(pictureSerial += 1)}`;
  remember(pictureRecords, layersJson, [...records, ...appended, ...trailing], PICTURE_CACHE_ENTRIES);
  remember(foldedPictures, key, layersJson, PICTURE_CACHE_ENTRIES);
  return layersJson;
}
