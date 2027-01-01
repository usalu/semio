/** 🪧️ What a paint surface says when no pixel layer can take the tool, and the way out of it.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | the pixel tools}.
 */
import { SharedBorderRow, SharedBorderRowCell, useTranslation } from "@semio-tech/ui-react";
import { isPlainActivationKey } from "@semio-tech/ui/modules/dom-event-binding";
import { isStrokeTool, type Tool } from "../🖌️tools/🟦️.ts";

export const PAINT2D_NO_LAYER_LABELS = {
  en: { empty: "This image has no pixel layer yet", unselected: "Select a pixel layer to edit", add: "Add pixel layer" },
  de: { empty: "Dieses Bild hat noch keine Pixelebene", unselected: "Eine Pixelebene zum Bearbeiten auswählen", add: "Pixelebene hinzufügen" },
} as const;

export type NoPixelLayerNoticeV1 = "empty" | "unselected" | null;

/** 🚦️ An image without a pixel layer always says so; a painting tool without a selected layer says so before the first press; any other tool only after a press asked for a layer. Masks are not concerned. */
export function noPixelLayerNoticeV1(state: { readonly target: string; readonly loaded: boolean; readonly layers: number; readonly active: boolean; readonly tool: string; readonly pressed: boolean }): NoPixelLayerNoticeV1 {
  if (state.target !== "pixels" || !state.loaded || state.active) return null;
  if (state.layers === 0) return "empty";
  const paints = isStrokeTool(state.tool as Tool) || state.tool === "bucket" || state.tool === "gradient" || state.tool === "magicEraser";
  return paints || state.pressed ? "unselected" : null;
}

/** 📣️ The notice over the top of the surface, clear of the tool rails, with the button that adds a pixel layer. */
export function Paint2dNoPixelLayer({ notice, onAdd }: { readonly notice: Exclude<NoPixelLayerNoticeV1, null>; readonly onAdd: () => void }) {
  const { i18n } = useTranslation();
  const language = i18n.resolvedLanguage?.split("-")[0] as keyof typeof PAINT2D_NO_LAYER_LABELS | undefined;
  const text = language ? PAINT2D_NO_LAYER_LABELS[language] : undefined;
  if (!text) return null;
  return (
    <SharedBorderRow overlay="chip" className="absolute left-1/2 top-2 z-50 -translate-x-1/2 p-2 text-sm max-sm:top-1/2 max-sm:-translate-y-1/2" data-paint2d-no-layer={notice}>
      <SharedBorderRowCell><span role="status">{text[notice]}</span></SharedBorderRowCell>
      <SharedBorderRowCell>
        <button type="button" onClick={onAdd} onKeyDown={event => {
          if (event.key !== "Enter" || event.defaultPrevented || event.nativeEvent.isComposing || !isPlainActivationKey(event)) return;
          event.preventDefault();
          if (!event.repeat) event.currentTarget.click();
        }}>{text.add}</button>
      </SharedBorderRowCell>
    </SharedBorderRow>
  );
}
