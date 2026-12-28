/** 🎞️ Presentation mode: the pages of a drawing and the ephemeral page state its keys and pointer zones drive. Nothing here is stored in a document. Twin of `🦀️.rs`. */

export const PRESENTATION_PADDING_PX = 24;

export type PresentationEvent = { readonly kind: "start" | "goTo"; readonly page: number } | { readonly kind: "next" | "previous" | "first" | "last" | "exit" };
export type PresentationPage = [number, number, number, number];

/** 🗂️ The pages `[x0, y0, x1, y1]`: every artboard `[x, y, width, height]` in order, else the whole drawing, else none. */
export function presentationPages(artboards: readonly (readonly [number, number, number, number])[], drawing: Readonly<PresentationPage> | null): PresentationPage[] {
  const usable = (page: Readonly<PresentationPage>) => page.every(Number.isFinite) && page[2] >= page[0] && page[3] >= page[1];
  const pages = artboards.map(([x, y, width, height]): PresentationPage => [x, y, x + width, y + height]).filter(usable);
  if (pages.length) return pages;
  return drawing && usable(drawing) ? [[...drawing]] : [];
}

/** 🔀️ The shown page after `event`, `null` while not presenting. The ends hold, and a page count that shrank meanwhile clamps the page. */
export function presentationStep(page: number | null, pages: number, event: PresentationEvent): number | null {
  const last = pages - 1;
  if (last < 0) return null;
  if (event.kind === "start") return Math.min(event.page, last);
  if (page === null) return null;
  const shown = Math.min(page, last);
  switch (event.kind) {
    case "next": return Math.min(shown + 1, last);
    case "previous": return Math.max(shown - 1, 0);
    case "first": return 0;
    case "last": return last;
    case "goTo": return Math.min(event.page, last);
    default: return null;
  }
}

/** ⌨️ The event of a DOM key name; `null` leaves the key alone. */
export function presentationKey(key: string, shift: boolean): PresentationEvent | null {
  if (key === " " && shift) return { kind: "previous" };
  if ([" ", "Enter", "ArrowRight", "ArrowDown", "PageDown"].includes(key)) return { kind: "next" };
  if (["Backspace", "ArrowLeft", "ArrowUp", "PageUp"].includes(key)) return { kind: "previous" };
  if (key === "Home") return { kind: "first" };
  if (key === "End") return { kind: "last" };
  return key === "Escape" ? { kind: "exit" } : null;
}

/** 👆️ A release at `x` of a surface `width` wide: the left third and the secondary button go back, the rest goes on. */
export function presentationPointer(x: number, width: number, button: number): PresentationEvent | null {
  if (button === 0) return { kind: x < width / 3 ? "previous" : "next" };
  return button === 2 ? { kind: "previous" } : null;
}
