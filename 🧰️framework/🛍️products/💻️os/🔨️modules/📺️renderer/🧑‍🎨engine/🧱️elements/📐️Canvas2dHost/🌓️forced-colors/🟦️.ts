/** 🌓️ Under forced colours the canvas chrome an app marks `chrome` — selection outlines, handles, guides, previews — and the host's
 * own rings are painted in the system colours; the artwork keeps its authored ones. */

export type CanvasRgbaV1 = readonly [number, number, number, number];
export type CanvasSystemColorsV1 = { readonly ink: CanvasRgbaV1; readonly highlight: CanvasRgbaV1; readonly paper: CanvasRgbaV1 };
export type CanvasChromeRecordV1 = { readonly chrome?: boolean; readonly fill?: { readonly color?: readonly number[] } | undefined; readonly stroke?: { readonly color?: readonly number[] } | undefined };

/** 🎨️ One record as forced colours paint it: its stroke in the highlight, a light handle fill in the paper, a solid fill in the
 * highlight and a translucent wash not at all. Records without the `chrome` mark come back unchanged. */
export function canvasForcedRecordV1<R extends CanvasChromeRecordV1>(record: R, colors: CanvasSystemColorsV1): R {
  if (record.chrome !== true) return record;
  const [red = 0, green = 0, blue = 0, alpha = 1] = record.fill?.color ?? [];
  const light = 0.2126 * red + 0.7152 * green + 0.0722 * blue > 0.9;
  return {
    ...record,
    fill: record.fill && alpha >= 0.5 ? { ...record.fill, color: light ? colors.paper : colors.highlight } : undefined,
    stroke: record.stroke ? { ...record.stroke, color: colors.highlight } : undefined,
  };
}

/** 🖌️ A colour as canvas CSS. */
export function canvasRgbaCssV1([red, green, blue, alpha]: CanvasRgbaV1): string {
  return `rgba(${Math.round(red * 255)}, ${Math.round(green * 255)}, ${Math.round(blue * 255)}, ${alpha})`;
}

/** 🔎️ The system colours while forced colours or more contrast are asked for, `null` otherwise. */
export function readCanvasSystemColorsV1(canvas: HTMLCanvasElement): CanvasSystemColorsV1 | null {
  const view = canvas.ownerDocument.defaultView;
  if (!view?.matchMedia || !(view.matchMedia("(forced-colors: active)").matches || view.matchMedia("(prefers-contrast: more)").matches)) return null;
  const probe = canvas.ownerDocument.createElement("span");
  probe.style.display = "none";
  canvas.ownerDocument.body.appendChild(probe);
  const read = (keyword: string, fallback: CanvasRgbaV1): CanvasRgbaV1 => {
    probe.style.color = keyword;
    const channels = view.getComputedStyle(probe).color.match(/[\d.]+/gu)?.map(Number);
    return channels && channels.length >= 3 ? [channels[0]! / 255, channels[1]! / 255, channels[2]! / 255, 1] : fallback;
  };
  const colors = { ink: read("CanvasText", [0, 0, 0, 1]), highlight: read("Highlight", [0, 0.35, 0.8, 1]), paper: read("Canvas", [1, 1, 1, 1]) };
  probe.remove();
  return colors;
}
