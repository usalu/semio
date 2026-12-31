import { SharedBorderRow, sharedBorderlessBoxProps } from "@semio-tech/ui-react";
import type { KeyboardEvent } from "react";

type GalleryAction = { readonly action: string; readonly args: Record<string, unknown> };
type GalleryQuickAction = GalleryAction & { readonly label: string };
type GalleryItem = { readonly id: string; readonly label: string; readonly badge?: string; readonly selected?: boolean; readonly dataUrl?: string; readonly activate: GalleryAction; readonly quickAction?: GalleryQuickAction };
type Gallery = { readonly label: string; readonly items: readonly GalleryItem[] };

/** 🗂️ Reads the actionable cards accompanying an image grid. */
export function canvasGalleryV1(layers: readonly Readonly<Record<string, unknown>>[]): Gallery | undefined {
  const label = layers.find(layer => layer?.kind === "meta" && typeof layer.gallery === "string")?.gallery;
  if (typeof label !== "string") return;
  const safeUrl = (value: unknown) => typeof value === "string" && /^data:image\/(?:png|jpeg);base64,/u.test(value) ? value : undefined;
  const previews = new Map<string, string>();
  const items: GalleryItem[] = [];
  for (const layer of layers) {
    if (layer?.kind !== "gallery-preview" || typeof layer.photoId !== "string") continue;
    const url = safeUrl(layer.dataUrl);
    if (url) previews.set(layer.photoId, url);
  }
  for (const layer of layers) {
    if (layer?.kind !== "image" || typeof layer.id !== "string" || typeof layer.label !== "string") continue;
    const action = layer.activate as Partial<GalleryAction> | null | undefined;
    if (typeof action?.action !== "string" || !action.args || typeof action.args !== "object" || Array.isArray(action.args)) continue;
    const quick = layer.quickAction as Partial<GalleryQuickAction> | null | undefined;
    const quickAction = typeof quick?.label === "string" && quick.label.length > 0 && typeof quick.action === "string" && quick.action.length > 0 && quick.args && typeof quick.args === "object" && !Array.isArray(quick.args) ? { label: quick.label, action: quick.action, args: quick.args } : undefined;
    items.push({ id: layer.id, label: layer.label, badge: typeof layer.badge === "string" ? layer.badge : undefined, selected: layer.selected === true, dataUrl: previews.get(layer.id) ?? safeUrl(layer.dataUrl), activate: { action: action.action, args: action.args }, quickAction });
  }
  return { label, items };
}

/** 🧭️ Moves focus in the displayed grid when its responsive column count changes. */
function focusAdjacentCard(event: KeyboardEvent<HTMLButtonElement>): void {
  const horizontal = event.key === "ArrowLeft" || event.key === "ArrowRight";
  if (!horizontal && event.key !== "ArrowUp" && event.key !== "ArrowDown") return;
  event.preventDefault();
  event.stopPropagation();

  const card = event.currentTarget.parentElement;
  const grid = card?.parentElement;
  if (!card || !grid) return;
  const reverse = horizontal && getComputedStyle(grid).direction === "rtl";
  const backward = event.key === "ArrowLeft" || event.key === "ArrowUp";
  const previous = backward !== reverse;
  const sibling = (element: Element) => previous ? element.previousElementSibling : element.nextElementSibling;
  const { top, left } = card.getBoundingClientRect();

  if (horizontal) {
    const candidate = sibling(card);
    if (candidate?.getBoundingClientRect().top === top) candidate.querySelector("button")?.focus();
    return;
  }

  let next: Element | undefined;
  let nextTop: number | undefined;
  let closestColumn = Infinity;
  for (let candidate = sibling(card); candidate; candidate = sibling(candidate)) {
    const rect = candidate.getBoundingClientRect();
    if (rect.top === top) continue;
    if (nextTop !== undefined && rect.top !== nextTop) break;
    nextTop = rect.top;
    const column = Math.abs(rect.left - left);
    if (column < closestColumn) {
      next = candidate;
      closestColumn = column;
    }
  }
  next?.querySelector("button")?.focus();
}

/** 🖼️ Shows image cards as native targets for mouse, touch and keyboard. */
export function CanvasGalleryV1({ gallery, run }: { readonly gallery: Gallery; readonly run: (action: string, args: Record<string, unknown>) => void }) {
  return (
    <section aria-label={gallery.label} className="h-full min-h-0 overflow-auto">
      <SharedBorderRow as="ul" role="list" wrap className="m-0 list-none p-0">
        {gallery.items.map(item => (
          <SharedBorderRow as="li" key={item.id} framed={false} data-shared-border-cell="" orientation="vertical" className="min-w-0 basis-32 grow">
            <button
              type="button" data-shared-border-cell="" {...sharedBorderlessBoxProps}
              title={item.label}
              aria-label={item.badge ? `${item.label} ${item.badge}` : item.label}
              aria-current={item.selected || undefined}
              onClick={() => run(item.activate.action, item.activate.args)}
              onKeyDown={event => {
                if (event.nativeEvent.isComposing || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
                if (event.key !== "Enter") return focusAdjacentCard(event);
                event.preventDefault();
                event.stopPropagation();
                if (!event.repeat) run(item.activate.action, item.activate.args);
              }}
              className="grid h-full w-full min-w-0 p-single text-start focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-current aria-[current=true]:outline-2 aria-[current=true]:outline-current"
            >
              <span className="aspect-[4/3] overflow-hidden bg-current/5">
                {item.dataUrl && <img alt="" src={item.dataUrl} decoding="async" loading="lazy" className="h-full w-full object-contain" draggable={false} />}
              </span>
              <span className="truncate px-1 text-sm">{item.label}</span>
              {item.badge && <span className="px-1 text-xs">{item.badge}</span>}
            </button>
            {item.quickAction && <button
              type="button" data-shared-border-cell="" {...sharedBorderlessBoxProps}
              aria-label={`${item.quickAction.label} ${item.label}`}
              onClick={() => { if (item.quickAction) run(item.quickAction.action, item.quickAction.args); }}
              className="min-h-11 w-full px-single text-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-current"
            >{item.quickAction.label}</button>}
          </SharedBorderRow>
        ))}
      </SharedBorderRow>
    </section>
  );
}
