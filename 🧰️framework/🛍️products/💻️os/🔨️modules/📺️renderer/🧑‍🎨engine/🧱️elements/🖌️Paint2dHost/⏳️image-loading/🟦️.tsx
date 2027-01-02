/** ⏳️ What a raster surface shows while its images are still coming: a neutral placeholder over every layer that has no
 * picture yet and the loading progress, which the person can cancel and resume.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | Paint2dHost}.
 */

import { useEffect, useState, useSyncExternalStore, type ReactNode } from "../../⚛️react-port/🟦️.ts";
import { SharedBorderRow, useTranslation } from "@semio-tech/ui-react";
import type { ObservedCameraRefV1 } from "../../📐️Canvas2dHost/📷️camera-math/🟦️.ts";
import type { PixelLayer } from "../✍️editing/🟦️.ts";

export const PAINT2D_IMAGE_LABELS = {
  en: { placeholder: "Image not loaded yet", loading: "Loading images", cancelled: "Image loading cancelled", cancel: "Cancel", resume: "Resume" },
  de: { placeholder: "Bild noch nicht geladen", loading: "Bilder werden geladen", cancelled: "Laden der Bilder abgebrochen", cancel: "Abbrechen", resume: "Fortsetzen" },
} as const;

/** ⏱️ How long an image may take before its layer gets a placeholder, so that a fast load never flickers. */
export const PAINT2D_PLACEHOLDER_DELAY_MILLISECONDS = 300;

/** ⏲️ Shows its children once they were wanted for {@link PAINT2D_PLACEHOLDER_DELAY_MILLISECONDS}. */
function Delayed({ children }: { readonly children: ReactNode }) {
  const [due, setDue] = useState(false);
  useEffect(() => {
    const timer = setTimeout(() => setDue(true), PAINT2D_PLACEHOLDER_DELAY_MILLISECONDS);
    return () => clearTimeout(timer);
  }, []);
  return due ? children : null;
}

function useImageLabels() {
  const { i18n } = useTranslation();
  const language = i18n.resolvedLanguage?.split("-")[0] as keyof typeof PAINT2D_IMAGE_LABELS | undefined;
  return language ? PAINT2D_IMAGE_LABELS[language] : undefined;
}

type PlaceholderProps = { readonly layers: readonly PixelLayer[]; readonly camera: ObservedCameraRefV1 };

/** ▫️ One neutral rectangle where each layer without a picture will appear, following the camera. */
export function Paint2dImagePlaceholders(props: PlaceholderProps) {
  return props.layers.length === 0 ? null : <ObservedImagePlaceholders {...props} />;
}

function ObservedImagePlaceholders({ layers, camera }: PlaceholderProps) {
  const text = useImageLabels();
  const view = useSyncExternalStore(camera.subscribe, () => camera.current, () => camera.current);
  const screen = (x: number, y: number) => [(x - view.x) * view.zoom, (y - view.y) * view.zoom] as const;
  return (
    <svg data-paint2d-image-placeholders="" className="pointer-events-none absolute left-1/2 top-1/2 z-10 overflow-visible text-muted-foreground" width="1" height="1">
      {layers.map((layer) => {
        const [a, b, c, d, e, f] = layer.matrix as [number, number, number, number, number, number];
        const corners = [[0, 0], [layer.width, 0], [layer.width, layer.height], [0, layer.height]].map(([x, y]) => screen(a * x! + c * y! + e, b * x! + d * y! + f));
        const center = screen((a * layer.width + c * layer.height) / 2 + e, (b * layer.width + d * layer.height) / 2 + f);
        return (
          <Delayed key={layer.id}><g data-layer-id={layer.id} role="img" aria-label={text ? `${layer.name}: ${text.placeholder}` : layer.name}>
            <polygon points={corners.map((corner) => corner.join(",")).join(" ")} fill="currentColor" fillOpacity={0.16} stroke="currentColor" strokeDasharray="6 4" />
            {text ? <text x={center[0]} y={center[1]} textAnchor="middle" dominantBaseline="middle" fill="currentColor" fontSize={12} aria-hidden="true">{text.placeholder}</text> : null}
          </g></Delayed>
        );
      })}
    </svg>
  );
}

/** 📶️ The loading images of one surface: how far they are, and a button that stops asking for them or asks again. */
export function Paint2dImageProgress({ received, total, cancelled, onCancel, onResume }: { readonly received: number; readonly total: number; readonly cancelled: boolean; readonly onCancel: () => void; readonly onResume: () => void }) {
  const text = useImageLabels();
  return (
    <SharedBorderRow overlay="chip" edges={["bottom"]} className="absolute inset-x-0 top-0 z-50 text-sm" data-paint2d-image-progress={cancelled ? "cancelled" : "loading"} onKeyDown={event => event.stopPropagation()}>
      <span data-shared-border-cell="" role="status" className="min-w-0 flex-1 px-double py-single">{cancelled ? text?.cancelled : text?.loading}</span>
      <div data-shared-border-cell="" className="flex w-1/4 items-center px-double">
        <progress className="w-full" aria-label={text?.loading} value={received} max={Math.max(1, total)} />
      </div>
      <button data-shared-border-cell="" type="button" className="min-h-6 shrink-0 px-double py-single hover:bg-hover-interactive-fill focus-visible:outline focus-visible:outline-2" onClick={cancelled ? onResume : onCancel}>{cancelled ? text?.resume : text?.cancel}</button>
    </SharedBorderRow>
  );
}
