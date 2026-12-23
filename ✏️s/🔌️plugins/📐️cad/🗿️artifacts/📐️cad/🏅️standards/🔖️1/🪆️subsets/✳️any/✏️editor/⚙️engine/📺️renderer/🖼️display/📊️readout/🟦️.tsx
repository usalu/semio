/** 📊️ The live information panel: readout rows and the values annotated in the scene as text that assistive technology can read. */
import { reactHostPort, type ReactNode } from "@semio-tech/ui-react";
import { parseLocalizedLabel, resolveLocalizedLabel, localizedLabel, type LabelLocale, type LabelTerminology } from "@semio-tech/s-spatial-kernel-ts/geometry/localized-label";
import type { DisplayQuantity, DisplayTone } from "@semio-tech/s-spatial-kernel-ts/geometry/interaction-spec";
import { type DisplayModel, type DisplayReadoutRow, type DisplayValue, formatDisplayText, formatMarker, formatQuantity, formatToned } from "../../../🎬️actions/🖼️display-model/🟦️.ts";
import { useCadLabelAxes } from "../../🗣️labels/🟦️.ts";

const PANEL_TITLE = localizedLabel("Live values", "Aktuelle Werte");
const ORDER_NAME = localizedLabel("Order", "Reihenfolge");
const DIMENSION_NAMES: Readonly<Partial<Record<DisplayQuantity, ReturnType<typeof localizedLabel>>>> = {
  length: localizedLabel("Length", "Länge"),
  angle: localizedLabel("Angle", "Winkel"),
  area: localizedLabel("Area", "Fläche"),
  volume: localizedLabel("Volume", "Volumen"),
};
const VALUE_NAME = localizedLabel("Value", "Wert");

export interface ReadoutLine {
  readonly key: string;
  readonly name: string;
  readonly text: string;
  readonly tone?: DisplayTone;
}

/** 🧾️ The panel lines of a display model: readout rows first, then annotated dimensions, angles and toned or valued labels. */
export function readoutLines(model: DisplayModel, terminology: LabelTerminology, locale: LabelLocale): readonly ReadoutLine[] {
  const rows: ReadoutLine[] = [];
  const annotations: ReadoutLine[] = [];
  for (const item of model.items) {
    const params = item.params;
    if (!params) continue;
    if (item.kind === "readout") {
      for (const row of params.rows as readonly DisplayReadoutRow[]) {
        const name = resolveLocalizedLabel(row.label, terminology, locale);
        rows.push({ key: `${item.id}.${row.id}`, name, text: formatToned(formatQuantity(row.value, row.quantity, locale, row.precision), row.tone, terminology, locale), ...(row.tone ? { tone: row.tone } : {}) });
      }
    } else if (item.kind === "dimension" || item.kind === "angle") {
      const quantity = params.quantity as DisplayQuantity;
      annotations.push({ key: item.id, name: resolveLocalizedLabel(DIMENSION_NAMES[quantity] ?? VALUE_NAME, terminology, locale), text: formatToned(formatQuantity(item.kind === "angle" ? Math.abs(params.value as number) : (params.value as number), quantity, locale, params.precision as number | undefined), params.tone as DisplayTone | undefined, terminology, locale), ...(params.tone ? { tone: params.tone as DisplayTone } : {}) });
    } else if (item.kind === "markers") {
      const tags = params.items as readonly { readonly value: number }[];
      annotations.push({ key: item.id, name: resolveLocalizedLabel(ORDER_NAME, terminology, locale), text: tags.map((tag) => formatMarker(tag.value, locale)).join(", ") });
    } else if (item.kind === "label" && (params.values || params.tone)) {
      const label = parseLocalizedLabel(params.text);
      if (!label) continue;
      const tone = params.tone as DisplayTone | undefined;
      annotations.push({ key: item.id, name: "", text: formatToned(formatDisplayText(label, params.values as Record<string, DisplayValue> | undefined, terminology, locale), tone, terminology, locale), ...(tone ? { tone } : {}) });
    }
  }
  return [...rows, ...annotations];
}

/** 📊️ The DOM panel beside the canvas. It stays mounted so that changes are announced politely; it is empty without values. */
export function InteractionReadout({ model, className }: { readonly model: DisplayModel; readonly className?: string }): ReactNode {
  const { terminology, locale } = useCadLabelAxes();
  const lines = reactHostPort.useMemo(() => readoutLines(model, terminology, locale), [model, terminology, locale]);
  return (
    <section
      lang={locale}
      aria-label={resolveLocalizedLabel(PANEL_TITLE, terminology, locale)}
      aria-live="polite"
      data-level="pane"
      hidden={lines.length === 0}
      className={className ?? "pointer-events-none absolute bottom-0 left-0 z-[3] max-w-full bg-background p-single text-xs text-foreground"}
    >
      <ul>
        {lines.map((line) => (
          <li key={line.key} data-tone={line.tone ?? "neutral"} className={line.tone === "error" || line.tone === "warning" ? "font-semibold" : undefined}>
            {line.name ? <span>{line.name}: </span> : null}
            <span>{line.text}</span>
          </li>
        ))}
      </ul>
    </section>
  );
}
