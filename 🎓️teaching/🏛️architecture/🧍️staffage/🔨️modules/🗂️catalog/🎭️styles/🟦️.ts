/** 🎭️ Semantic validation of styles and renditions: the registry entry of a style, the rendition of one asset in one style and the styles a manifest row declares.
 *
 * The JSON Schema (`🧬️schema/🎭️style/🔣️.json`) checks shape; this module checks meaning, with the stable codes of the style contract: `style-unknown`, `style-asset-mismatch`, `style-bone-unknown`,
 * `style-swatch-unknown`, `style-swatch-forbidden` (raised for the representations of an asset by `validateAsset`), `style-hatch-unknown`, `style-envelope`, `style-view-empty`, `style-range-invalid`,
 * `manifest-styles-mismatch`, and for the styled 3D bodies `style-volumes-mismatch`, `style-material-unknown`, `style-volume-empty` and `style-outline-unused` (with the kernel validators of body solids, see {@link volumeIssues}). A rendition is measured against the realistic representation of the asset at the same denominator: the shapes of the rendition replace the geometry of that representation, both are
 * evaluated in the default pose, and every edge of the bounding box of every view (the ground line excluded) may deviate from the realistic one by the `envelope.tolerance` of the style, relative to the realistic extent of that view.
 *
 * @see ../../../🧬️schema/🎭️style/🔣️.json — the normative contract
 * @see ../🟦️.ts — `Issue`, `validateAsset`, `validateManifest`
 * @see ../📥️files/🟦️.ts — `loadStyles`, `readRendition`
 */
import { PLANAR_VIEWPOINTS, SCALE_DENOMINATORS, STYLE_IDS } from "../../../🧬️schema/🟦️.ts";
import type { Asset, AuthoredRepresentation, Manifest, PlanarViewpoint, ScaleDenominator, Shape, Slug, StyleId, Text } from "../../../🧬️schema/🟦️.ts";
import type { Rendition, RenditionRepresentation, Style, StyleVolume } from "../../../🧬️schema/🎭️style/🟦️.ts";
import { evaluate } from "../../🧮️evaluation/🟦️.ts";
import { type Bounds3, boundsDeviation, restBounds, WORLD_AXES } from "../../🧊️volume/📦️bounds/🟦️.ts";
import type { Issue } from "../🟦️.ts";
import { volumeIssues, volumeTrapIssues } from "../🧊️volume/🟦️.ts";

/** 📋️ The codes of this module, in the order of the style contract (`style-analytic-view` is raised by depiction, the CLI and the viewer). */
export const STYLE_CODES = ["style-unknown", "style-asset-mismatch", "style-bone-unknown", "style-swatch-unknown", "style-swatch-forbidden", "style-hatch-unknown", "style-envelope", "style-view-empty", "style-range-invalid", "manifest-styles-mismatch", "style-analytic-view", "style-volumes-mismatch", "style-material-unknown", "style-volume-empty", "style-outline-unused", "ground-projection-type", "ground-projection-geometry"] as const;

/** 📂️ The folder of the styles: `🎭️styles` under the catalog root (the registry) and under every asset folder (its renditions). */
export const STYLES_FOLDER = "🎭️styles";

type Add = (path: string, code: string, en: string, de: string, data?: Issue["data"]) => void;

const text = (en: string, de: string): Text => ({ en, de });

function collector(): { readonly out: Issue[]; readonly add: Add } {
  const out: Issue[] = [];
  return { out, add: (path, code, en, de, data) => void out.push({ path, code, message: text(en, de), ...(data === undefined ? {} : { data }) }) };
}

function emptyTexts(value: unknown, path: string, add: Add): void {
  if (typeof value !== "object" || value === null) return;
  const record = value as Record<string, unknown>;
  if (typeof record.en === "string" || typeof record.de === "string") {
    for (const language of ["en", "de"] as const) if (typeof record[language] !== "string" || record[language].trim() === "") add(`${path}.${language}`, "text-empty", `Text needs a non-empty English and German version; "${language}" is missing or empty.`, `Text braucht eine nicht leere englische und deutsche Fassung; "${language}" fehlt oder ist leer.`);
    return;
  }
  for (const [key, entry] of Object.entries(record)) emptyTexts(entry, Array.isArray(value) ? `${path}[${key}]` : `${path}.${key}`, add);
}

function repeated(ids: readonly string[]): readonly string[] {
  const seen = new Set<string>();
  const again = new Set<string>();
  for (const id of ids) (seen.has(id) ? again : seen).add(id);
  return [...again];
}

/** ✅️ Every semantic problem of one registry entry: a known id (the folder it lives in, when given), the rendition kind that goes with the id (`asset` for realistic only), non-empty texts and unique hatch ids. */
export function validateStyle(style: Style, folder?: string): readonly Issue[] {
  const { out, add } = collector();
  if (!(STYLE_IDS as readonly string[]).includes(style.id)) add("style.id", "style-unknown", `Style "${style.id}" is none of ${STYLE_IDS.join(", ")}.`, `Stil "${style.id}" ist keiner von ${STYLE_IDS.join(", ")}.`);
  else if (folder !== undefined && folder !== style.id) add("style.id", "style-unknown", `Style "${style.id}" lives in the folder "${folder}"; the folder carries the style id.`, `Stil "${style.id}" liegt im Ordner "${folder}"; der Ordner trägt die Stil-Id.`);
  if ((style.id === "realistic") !== (style.rendition === "asset")) add("style.rendition", "style-unknown", `Style "${style.id}" declares the rendition "${style.rendition}"; only realistic is the asset itself ("asset"), every other style is a rendition "file".`, `Stil "${style.id}" nennt die Wiedergabe "${style.rendition}"; nur realistic ist das Asset selbst ("asset"), jeder andere Stil ist eine Wiedergabe "file".`);
  emptyTexts({ title: style.title, summary: style.summary }, "style", add);
  if (style.rendition === "file") {
    for (const id of repeated(style.hatches.map((hatch) => hatch.id))) add("style.hatches", "duplicate-id", `Hatch "${id}" of style "${style.id}" is listed more than once.`, `Schraffur "${id}" des Stils "${style.id}" ist mehrfach aufgeführt.`);
    emptyTexts({ hatches: style.hatches, swatches: style.swatches }, "style", add);
  }
  return out;
}

type Box = { readonly x0: number; readonly x1: number; readonly y0: number; readonly y1: number };

const key = (denominator: number): `${ScaleDenominator}` => `${denominator}` as `${ScaleDenominator}`;

/** 📦️ The bounding boxes of the views of a geometry; `body` shapes name the solids of `styled` when it is given, else those of the asset. */
function boxes(asset: Asset, geometry: AuthoredRepresentation["geometry"] | RenditionRepresentation["geometry"], realistic: AuthoredRepresentation, denominator: ScaleDenominator, styled?: StyleVolume): Readonly<Record<PlanarViewpoint, Box | null>> {
  const own = asset.volumes[key(denominator)];
  const volumes = styled === undefined || own.status !== "authored" ? asset.volumes : { ...asset.volumes, [key(denominator)]: { ...own, body: styled.body } };
  const derived: Asset = { ...asset, volumes, representations: { ...asset.representations, [key(denominator)]: { ...realistic, geometry } } };
  const state = evaluate(derived, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator } });
  const of = (viewpoint: PlanarViewpoint): Box | null => {
    const points = state.shapes[viewpoint].filter((shape) => shape.shape.role !== "ground").flatMap((shape) => shape.rings.flat());
    if (points.length === 0) return null;
    const xs = points.map((p) => p.x);
    const ys = points.map((p) => p.y);
    return { x0: Math.min(...xs), x1: Math.max(...xs), y0: Math.min(...ys), y1: Math.max(...ys) };
  };
  return { elevation: of("elevation"), front: of("front"), plan: of("plan") };
}

/** 📐️ The largest deviation of an edge of the box of a rendition from the realistic one, relative to the realistic extent of that axis. */
export function boxDeviation(styled: Box, realistic: Box): number {
  const width = Math.max(realistic.x1 - realistic.x0, 1e-9);
  const height = Math.max(realistic.y1 - realistic.y0, 1e-9);
  return Math.max(Math.abs(styled.x0 - realistic.x0) / width, Math.abs(styled.x1 - realistic.x1) / width, Math.abs(styled.y0 - realistic.y0) / height, Math.abs(styled.y1 - realistic.y1) / height);
}

function shapeIssues(asset: Asset, style: Extract<Style, { rendition: "file" }>, shapes: readonly Shape[], path: string, add: Add): void {
  const bones = new Set(asset.rig.bones.map((bone) => bone.id));
  const swatches = new Set(Object.keys(style.swatches));
  const hatches = new Set(style.hatches.map((hatch) => hatch.id));
  for (const id of repeated(shapes.map((shape) => shape.id))) add(path, "duplicate-id", `Shape "${id}" is drawn more than once in ${path}.`, `Form "${id}" ist mehrfach in ${path} gezeichnet.`);
  shapes.forEach((shape, index) => {
    const at = `${path}[${index}]`;
    const bone = (id: Slug, member: string): void => {
      if (!bones.has(id)) add(`${at}.${member}`, "style-bone-unknown", `Shape "${shape.id}" names the bone "${id}", which the rig of "${asset.id}" does not have; a rendition has no rig of its own.`, `Form "${shape.id}" nennt den Knochen "${id}", den das Rig von "${asset.id}" nicht hat; eine Wiedergabe hat kein eigenes Rig.`);
    };
    bone(shape.bone, "bone");
    if (shape.groundProjection !== undefined && typeof shape.groundProjection !== "boolean") add(`${at}.groundProjection`, "ground-projection-type", `Ground projection of shape "${shape.id}" must be a boolean.`, `Die Bodenprojektion der Form "${shape.id}" muss ein Wahrheitswert sein.`);
    if (shape.groundProjection && (shape.role !== "ground" || shape.kind === "member" || shape.kind === "loft" || shape.kind === "body" || shape.solid !== undefined || ("followTip" in shape && shape.followTip))) add(`${at}.groundProjection`, "ground-projection-geometry", `Ground projection of shape "${shape.id}" requires a planar ground shape without a solid or followTip.`, `Die Bodenprojektion der Form "${shape.id}" erfordert eine ebene Bodenform ohne Körper oder followTip.`);
    if (shape.solid?.kind === "revolved") bone(shape.solid.axisBone, "solid.axisBone");
    if (shape.kind === "member") for (const end of ["from", "to"] as const) if (shape[end].bone !== undefined) bone(shape[end].bone!, end);
    const swatch = shape.swatch;
    if (swatch === undefined) add(`${at}.swatch`, "style-swatch-unknown", `Shape "${shape.id}" has no swatch; every shape of a rendition names a swatch of the style "${style.id}".`, `Form "${shape.id}" hat keine Farbfläche; jede Form einer Wiedergabe nennt eine Farbfläche des Stils "${style.id}".`);
    else if (!swatches.has(swatch)) add(`${at}.swatch`, "style-swatch-unknown", `Shape "${shape.id}" names the swatch "${swatch}", which the palette of the style "${style.id}" does not have.`, `Form "${shape.id}" nennt die Farbfläche "${swatch}", die die Palette des Stils "${style.id}" nicht hat.`);
    if (shape.hatch !== undefined && !hatches.has(shape.hatch)) add(`${at}.hatch`, "style-hatch-unknown", `Shape "${shape.id}" names the hatch "${shape.hatch}", which the style "${style.id}" does not have.`, `Form "${shape.id}" nennt die Schraffur "${shape.hatch}", die der Stil "${style.id}" nicht hat.`);
  });
}

const VOLUME_CODES: Readonly<Record<string, string>> = { "volume-bone": "style-bone-unknown", "volume-material": "style-material-unknown" };

function bodyIssues(asset: Asset, style: Extract<Style, { rendition: "file" }>, volume: StyleVolume, path: string, add: Add): number {
  let found = 0;
  const note: Add = (...args) => {
    found += 1;
    add(...args);
  };
  if (volume.body.length === 0) {
    note(`${path}.body`, "style-volume-empty", `The styled body of 1:${volume.denominator} has no solid.`, `Der gestaltete Körper von 1:${volume.denominator} hat keinen Körper.`);
    return found;
  }
  if (volume.outlineMm !== undefined && style.look.outline === undefined) note(`${path}.outlineMm`, "style-outline-unused", `The styled body of 1:${volume.denominator} states an outline width of ${volume.outlineMm} mm but the style "${style.id}" has no look.outline, so there is no hull to thin.`, `Der gestaltete Körper von 1:${volume.denominator} nennt eine Konturbreite von ${volume.outlineMm} mm, aber der Stil "${style.id}" hat keine look.outline, also keine Hülle zum Verdünnen.`);
  const swatches = new Set(Object.keys(style.swatches));
  volume.body.forEach((solid, index) => {
    const swatch = (solid as { readonly swatch?: string }).swatch;
    if (swatch === undefined) note(`${path}.body[${index}].swatch`, "style-swatch-unknown", `Solid "${solid.id}" has no swatch; every solid of a styled body names a swatch of the style "${style.id}".`, `Körper "${solid.id}" hat keine Farbfläche; jeder Körper eines gestalteten Körpers nennt eine Farbfläche des Stils "${style.id}".`);
    else if (!swatches.has(swatch)) note(`${path}.body[${index}].swatch`, "style-swatch-unknown", `Solid "${solid.id}" names the swatch "${swatch}", which the palette of the style "${style.id}" does not have.`, `Körper "${solid.id}" nennt die Farbfläche "${swatch}", die die Palette des Stils "${style.id}" nicht hat.`);
  });
  const only = { ...asset, volumes: { [volume.denominator]: { status: "authored", denominator: volume.denominator, body: volume.body, thermal: [], structure: [], decisions: [] } } } as unknown as Asset;
  const prefix = `volumes.${volume.denominator}.body`;
  for (const issue of [...volumeIssues(only, true), ...volumeTrapIssues(only)]) {
    if (!issue.path.startsWith(prefix)) continue;
    note(`${path}${issue.path.slice(`volumes.${volume.denominator}`.length)}`, VOLUME_CODES[issue.code] ?? issue.code, issue.message.en, issue.message.de);
  }
  return found;
}

function envelopeIssues(asset: Asset, style: Extract<Style, { rendition: "file" }>, volume: StyleVolume, path: string, add: Add): void {
  const real = asset.volumes?.[key(volume.denominator)];
  if (real?.status !== "authored") return add(path, "style-range-invalid", `The asset "${asset.id}" has no authored realistic volume at 1:${volume.denominator} to measure the styled body against.`, `Das Asset "${asset.id}" hat kein erstelltes realistisches Volumen bei 1:${volume.denominator}, an dem sich der gestaltete Körper messen ließe.`);
  const styled = restBounds(asset, volume.body, volume.denominator);
  const reference = restBounds(asset, real.body, volume.denominator);
  if (styled === null || reference === null) return;
  boundsDeviation(styled as Bounds3, reference).forEach((deviation, axis) => {
    if (!(deviation <= style.envelope.tolerance)) add(`${path}.body`, "style-envelope", `The styled body of 1:${volume.denominator} leaves the realistic body at rest by ${(deviation * 100).toFixed(1)} % along ${WORLD_AXES[axis]}, more than the ${(style.envelope.tolerance * 100).toFixed(1)} % the style "${style.id}" allows.`, `Der gestaltete Körper von 1:${volume.denominator} verlässt den realistischen Körper in Ruhe um ${(deviation * 100).toFixed(1)} % entlang ${WORLD_AXES[axis]}, mehr als die ${(style.envelope.tolerance * 100).toFixed(1)} %, die der Stil "${style.id}" erlaubt.`, { axis: WORLD_AXES[axis], deviation });
  });
}

function volumesIssues(asset: Asset, style: Extract<Style, { rendition: "file" }>, rendition: Rendition, add: Add): void {
  const drawn = Object.keys(rendition.representations).sort();
  const modelled = Object.keys(rendition.volumes ?? {}).sort();
  const lacking = drawn.filter((scale) => !modelled.includes(scale));
  const extra = modelled.filter((scale) => !drawn.includes(scale) && asset.representations[scale as `${ScaleDenominator}`]?.status === "authored");
  if (lacking.length > 0 || extra.length > 0) add("volumes", "style-volumes-mismatch", `The styled bodies [${modelled.join(", ")}] and the drawn representations [${drawn.join(", ")}] must be the same scales: every scale of a rendition has its 2D drawing and its 3D body (a body without a drawing is allowed only where the asset has no drawing at that scale).`, `Die gestalteten Körper [${modelled.join(", ")}] und die gezeichneten Darstellungen [${drawn.join(", ")}] müssen dieselben Maßstäbe sein: jeder Maßstab einer Wiedergabe hat seine 2D-Zeichnung und seinen 3D-Körper (ein Körper ohne Zeichnung ist nur erlaubt, wo das Asset in diesem Maßstab keine Zeichnung hat).`, { drawn, modelled });
  for (const [name, volume] of Object.entries(rendition.volumes ?? {}) as [string, StyleVolume][]) {
    const path = `volumes.${name}`;
    if (name !== String(volume.denominator) || !(SCALE_DENOMINATORS as readonly number[]).includes(volume.denominator)) add(path, "style-range-invalid", `The styled body "${name}" declares the denominator ${volume.denominator}; its key is the preset denominator it is modelled for (${SCALE_DENOMINATORS.join(", ")}).`, `Der gestaltete Körper "${name}" nennt den Nenner ${volume.denominator}; sein Schlüssel ist der Preset-Nenner, für den er modelliert ist (${SCALE_DENOMINATORS.join(", ")}).`);
    emptyTexts(volume.decisions, `${path}.decisions`, add);
    if (bodyIssues(asset, style, volume, path, add) > 0) continue;
    try {
      envelopeIssues(asset, style, volume, path, add);
    } catch (error) {
      add(path, "style-envelope", `The styled body cannot be measured against the rig: ${(error as Error).message}`, `Der gestaltete Körper lässt sich nicht gegen das Rig messen: ${(error as Error).message}`);
    }
  }
}

/** ✅️ Every semantic problem of the rendition of an asset in a style: the style and the asset it names, a range that holds its denominator and has pens in the style, three views that draw something, bones, swatches and hatches that resolve, and the envelope of every view against the realistic representation at the same denominator. */
export function validateRendition(asset: Asset, style: Style, rendition: Rendition): readonly Issue[] {
  const { out, add } = collector();
  if (style.rendition !== "file" || rendition.style !== style.id) {
    add("style", "style-unknown", `The rendition is of the style "${rendition.style}" but the registry entry is "${style.id}" (${style.rendition}); only the styles whose rendition is "file" have rendition files.`, `Die Wiedergabe gehört zum Stil "${rendition.style}", der Registereintrag ist aber "${style.id}" (${style.rendition}); nur Stile mit der Wiedergabe "file" haben Wiedergabedateien.`);
    return out;
  }
  if (rendition.asset !== asset.id) add("asset", "style-asset-mismatch", `The rendition is of the asset "${rendition.asset}" but it is validated against "${asset.id}".`, `Die Wiedergabe gehört zum Asset "${rendition.asset}", wird aber gegen "${asset.id}" geprüft.`);
  emptyTexts(rendition.provenance.notes, "provenance.notes", add);
  for (const [name, representation] of Object.entries(rendition.representations) as [string, RenditionRepresentation][]) {
    const path = `representations.${name}`;
    const { denominator, validRange } = representation;
    const range = (en: string, de: string, data?: Issue["data"]): void => add(path, "style-range-invalid", en, de, data);
    if (name !== String(denominator) || !(SCALE_DENOMINATORS as readonly number[]).includes(denominator)) range(`The representation "${name}" declares the denominator ${denominator}; its key is the preset denominator it is drawn for (${SCALE_DENOMINATORS.join(", ")}).`, `Die Darstellung "${name}" nennt den Nenner ${denominator}; ihr Schlüssel ist der Preset-Nenner, für den sie gezeichnet ist (${SCALE_DENOMINATORS.join(", ")}).`);
    if (!(validRange.minDenominator > 0 && validRange.minDenominator <= denominator && denominator <= validRange.maxDenominator)) range(`The valid range ${validRange.minDenominator}..${validRange.maxDenominator} of 1:${denominator} must be positive and contain its own denominator.`, `Der Gültigkeitsbereich ${validRange.minDenominator}..${validRange.maxDenominator} von 1:${denominator} muss positiv sein und den eigenen Nenner enthalten.`, { minDenominator: validRange.minDenominator, maxDenominator: validRange.maxDenominator, denominator });
    if (style.pens[key(denominator)] === undefined) range(`The style "${style.id}" has no pens for 1:${denominator}, so it cannot be drawn there.`, `Der Stil "${style.id}" hat keine Stifte für 1:${denominator}, kann dort also nicht gezeichnet werden.`);
    const realistic = asset.representations[key(denominator)];
    if (realistic?.status === "authored" && (realistic.validRange.minDenominator !== validRange.minDenominator || realistic.validRange.maxDenominator !== validRange.maxDenominator)) range(`The valid range ${validRange.minDenominator}..${validRange.maxDenominator} of 1:${denominator} must equal the range ${realistic.validRange.minDenominator}..${realistic.validRange.maxDenominator} of the asset.`, `Der Gültigkeitsbereich ${validRange.minDenominator}..${validRange.maxDenominator} von 1:${denominator} muss dem Bereich ${realistic.validRange.minDenominator}..${realistic.validRange.maxDenominator} des Assets entsprechen.`, { minDenominator: validRange.minDenominator, maxDenominator: validRange.maxDenominator, denominator });
    if (realistic?.status !== "authored") range(`The asset "${asset.id}" has no authored realistic representation at 1:${denominator} to measure the rendition against.`, `Das Asset "${asset.id}" hat keine gezeichnete realistische Darstellung bei 1:${denominator}, an der sich die Wiedergabe messen ließe.`);
    let empty = false;
    for (const viewpoint of PLANAR_VIEWPOINTS) {
      const shapes = representation.geometry[viewpoint];
      if (shapes.length === 0) {
        empty = true;
        add(`${path}.geometry.${viewpoint}`, "style-view-empty", `The ${viewpoint} view of 1:${denominator} draws no shape.`, `Die Ansicht ${viewpoint} von 1:${denominator} zeichnet keine Form.`);
      } else shapeIssues(asset, style, shapes, `${path}.geometry.${viewpoint}`, add);
    }
    if (empty || realistic?.status !== "authored" || out.some((issue) => issue.path.startsWith(path) && (issue.code === "style-bone-unknown" || issue.code === "style-range-invalid"))) continue;
    emptyTexts(representation.decisions, `${path}.decisions`, add);
    try {
      const styled = boxes(asset, representation.geometry, realistic, denominator, rendition.volumes?.[key(denominator)]);
      const reference = boxes(asset, realistic.geometry, realistic, denominator);
      for (const viewpoint of PLANAR_VIEWPOINTS) {
        const a = styled[viewpoint];
        const b = reference[viewpoint];
        if (a === null || b === null) continue;
        const deviation = boxDeviation(a, b);
        if (!(deviation <= style.envelope.tolerance)) add(`${path}.geometry.${viewpoint}`, "style-envelope", `The ${viewpoint} view of 1:${denominator} leaves the realistic bounding box by ${(deviation * 100).toFixed(1)} %, more than the ${(style.envelope.tolerance * 100).toFixed(1)} % the style "${style.id}" allows.`, `Die Ansicht ${viewpoint} von 1:${denominator} weicht um ${(deviation * 100).toFixed(1)} % von der realistischen Hüllbox ab, mehr als die ${(style.envelope.tolerance * 100).toFixed(1)} %, die der Stil "${style.id}" erlaubt.`, { viewpoint, denominator, deviation, tolerance: style.envelope.tolerance });
      }
    } catch (error) {
      add(path, "style-envelope", `The rendition cannot be evaluated against the rig: ${(error as Error).message}`, `Die Wiedergabe lässt sich nicht gegen das Rig auswerten: ${(error as Error).message}`);
    }
  }
  volumesIssues(asset, style, rendition, add);
  return out;
}

/** 📋️ Every disagreement between the `styles` of the manifest rows and the rendition files on disk: a row always lists `realistic`, and exactly the styles that have a rendition file (`available` maps an asset id to its styles, realistic included or not; an asset missing from it has only realistic). */
export function manifestStylesIssues(manifest: Manifest, available: ReadonlyMap<Slug, readonly StyleId[]> = new Map()): readonly Issue[] {
  const { out, add } = collector();
  manifest.entries.forEach((entry, index) => {
    const found = new Set<StyleId>(["realistic", ...(available.get(entry.id) ?? [])]);
    const declared = new Set<StyleId>(entry.styles);
    const unknown = entry.styles.filter((style) => !(STYLE_IDS as readonly string[]).includes(style));
    const sorted = (set: ReadonlySet<StyleId>): string[] => STYLE_IDS.filter((style) => set.has(style));
    if (unknown.length > 0 || declared.size !== entry.styles.length || sorted(declared).join() !== sorted(found).join()) add(`entries[${index}].styles`, "manifest-styles-mismatch", `Entry "${entry.id}" declares the styles [${entry.styles.join(", ")}] but its folder has [${sorted(found).join(", ")}]; realistic is always listed and every other style needs its rendition file.`, `Eintrag "${entry.id}" nennt die Stile [${entry.styles.join(", ")}], sein Ordner hat aber [${sorted(found).join(", ")}]; realistic steht immer da und jeder andere Stil braucht seine Wiedergabedatei.`, { declared: entry.styles, found: sorted(found) });
  });
  return out;
}
