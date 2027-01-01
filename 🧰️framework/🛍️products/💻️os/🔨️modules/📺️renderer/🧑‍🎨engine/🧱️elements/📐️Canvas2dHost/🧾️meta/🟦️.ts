/** 🧾️ What a canvas picture says about itself: its meta records. `layersJson` is a name for a picture, not its text, so
 * nothing may be looked for in the string; the records are read once per picture. */
import { canvas2dLayerRecords } from "@semio-tech/framework";

export type CanvasMetaV1 = Readonly<Record<string, unknown>>;

const PICTURES_HELD = 16;
const held = new Map<string, readonly CanvasMetaV1[]>();
const none: readonly CanvasMetaV1[] = [];

/** 🔎️ The meta records of a picture, none without one. */
export function canvasMetaV1(layersJson: string | undefined): readonly CanvasMetaV1[] {
  if (!layersJson) return none;
  const read = held.get(layersJson);
  if (read !== undefined) return read;
  const records = canvas2dLayerRecords(layersJson) as readonly (CanvasMetaV1 & { readonly role?: string })[];
  if (records.length === 0) return none;
  const metas = records.filter((record) => record?.role === "meta");
  held.set(layersJson, metas);
  if (held.size > PICTURES_HELD) held.delete(held.keys().next().value!);
  return metas;
}

/** 🔎️ The first value a meta record of the picture gives for `key`. */
export const canvasMetaValueV1 = <Value>(layersJson: string | undefined, key: string): Value | undefined => canvasMetaV1(layersJson).find((record) => record[key] !== undefined)?.[key] as Value | undefined;

function resolveCanvasInteraction(metas: readonly CanvasMetaV1[]) {
  const value = (key: string) => metas.find(record => record[key] !== undefined)?.[key];
  const enabled = (key: string) => metas.some(record => record[key] === true);
  const utility = value("utility");
  const shape = value("localDrag");
  const pickDrag = value("pickDrag");
  const keepsView = value("keepsView");
  const hoverGeometry = value("hoverGeometry");
  const nudge = value("nudge") as { readonly step?: unknown; readonly large?: unknown } | undefined;
  return {
    utility: typeof utility === "string" ? utility : undefined,
    running: enabled("gesture"),
    cycle: enabled("gestureCycle"),
    effectDraft: enabled("effectDraft"),
    hover: value("hover") !== false,
    hoverGeometry: typeof hoverGeometry === "string" && hoverGeometry.length > 0 ? hoverGeometry : null,
    leftDragPans: enabled("leftDragPans"),
    rightDragPans: enabled("rightDragPans"),
    releaseAfterMove: enabled("releaseAfterMove"),
    localDrag: shape === "rectangle" || shape === "lasso" ? shape : null,
    localSelect: enabled("localSelect"),
    pickDrag: typeof pickDrag === "string" ? pickDrag : null,
    nudge: typeof nudge?.step === "number" && typeof nudge.large === "number" ? { step: nudge.step, large: nudge.large } : null,
    rulers: enabled("rulers"),
    secondaryPresses: enabled("secondaryPresses"),
    secondaryGesture: enabled("secondaryGesture"),
    contextPick: enabled("contextPick"),
    keepsView: typeof keepsView === "number" ? keepsView : null,
  } as const;
}

/** ✋️ The utilities that pick, mark and move: the transform handles a selection brings with it do not take the canvas away from them. */
const selects = (utility: string) => utility === "transform" || utility.startsWith("select");

const interactions = new WeakMap<readonly CanvasMetaV1[], ReturnType<typeof resolveCanvasInteraction>>();

/** ✍️ The pointer, keyboard, camera and toolbar read one interaction snapshot per picture. */
/** 📷️ Whether a canvas answers the question for its camera. One that keeps its own view reports none, so it must not count as a camera: an opening would otherwise wait for an answer that never comes. */
export function answersForCameraV1(cameraSync: boolean, layersJson: string | undefined): boolean {
  return cameraSync && canvasInteractionV1(layersJson).keepsView === null;
}

export function canvasInteractionV1(layersJson: string | undefined, activeUtility?: string) {
  const metas = canvasMetaV1(layersJson);
  let interaction = interactions.get(metas);
  if (!interaction) {
    interaction = resolveCanvasInteraction(metas);
    interactions.set(metas, interaction);
  }
  if (activeUtility === undefined || activeUtility === (interaction.utility ?? "select")) return interaction;
  if (interaction.utility === undefined || (selects(interaction.utility) && selects(activeUtility))) return { ...interaction, utility: activeUtility };
  return { ...interaction, utility: activeUtility, localDrag: null, localSelect: false, pickDrag: null, nudge: null, leftDragPans: false, releaseAfterMove: false };
}
