/** 👁️ Colour-vision simulation of the canvas drawing: the meta record names a deficiency and an SVG matrix filter shows it. Nothing is exported.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | Canvas2dHost}; importers import this module directly.
 */
import { canvasMetaValueV1 } from "../🧾️meta/🟦️.ts";
import { useId, type ReactNode } from "../../⚛️react-port/🟦️.ts";
import { feColorMatrix, visionMatrix, type Deficiency } from "@semio-tech/ui-contract/colour/vision";

const DEFICIENCIES: readonly Deficiency[] = ["protan", "deutan", "tritan", "achroma"];

/** 🔎️ The deficiency the meta record asks for, `null` for normal vision. */
export function canvasColourVisionV1(layersJson: string | undefined): Deficiency | null {
  const mode = canvasMetaValueV1<{ readonly mode?: string }>(layersJson, "colourVision")?.mode;
  return DEFICIENCIES.find(entry => entry === mode) ?? null;
}

/** 👁️ Shows `children` as seen with the deficiency of `layersJson`. */
export function CanvasColourVisionV1({ layersJson, surfaceId, children }: { readonly layersJson: string | undefined; readonly surfaceId: string; readonly children: ReactNode }) {
  const deficiency = canvasColourVisionV1(layersJson);
  const id = `vision-${surfaceId.replace(/[^A-Za-z0-9_-]/g, "-")}-${useId()}`;
  return <>
    {deficiency ? <svg aria-hidden="true" width="0" height="0" className="absolute"><filter id={id} colorInterpolationFilters="linearRGB"><feColorMatrix type="matrix" values={feColorMatrix(visionMatrix(deficiency, 1)).join(" ")} /></filter></svg> : null}
    <div className="h-full w-full" style={deficiency ? { filter: `url("#${id}")` } : undefined}>{children}</div>
  </>;
}
