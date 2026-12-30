import { useLayoutEffect, useRef } from "../../⚛️react-port/🟦️.ts";
import { SharedBorderRow, sharedBorderlessBoxProps } from "@semio-tech/ui-react";
import type { CompletionItem } from "../🏷️editor-types/🟦️.ts";

/** 🔤️ Presents completion choices without taking focus from the editor. */
export function CompletionChoices({ popupId, editorName, position, completions, completionIndex, applyCompletion }: {
  readonly popupId: string; readonly editorName: string; readonly position: { readonly x: number; readonly y: number } | null;
  readonly completions: readonly CompletionItem[]; readonly completionIndex: number; readonly applyCompletion: (item: CompletionItem) => void;
}) {
  const frame = useRef<HTMLElement | null>(null);
  const viewport = useRef<HTMLElement | null>(null);
  const x = position?.x ?? 0;
  const y = position?.y ?? 0;
  useLayoutEffect(() => {
    const popup = frame.current;
    const pane = popup?.parentElement;
    const list = viewport.current;
    if (!popup || !pane || !list) return;
    const place = () => {
      const height = pane.clientHeight;
      const above = Math.max(0, Math.min(height, y));
      const below = Math.max(0, Math.min(height, height - y - 18));
      const flip = above > below && below < list.scrollHeight;
      popup.style.left = Math.max(0, Math.min(x, pane.clientWidth - popup.offsetWidth)) + "px";
      popup.style.maxHeight = `min(12rem, ${flip ? above : below}px)`;
      popup.style.top = (flip ? above - popup.offsetHeight : height - below) + "px";
      revealChoice(list);
    };
    place();
    if (typeof ResizeObserver === "undefined") return;
    const resize = new ResizeObserver(place);
    resize.observe(pane);
    resize.observe(popup);
    return () => resize.disconnect();
  }, [x, y, completions]);
  useLayoutEffect(() => {
    if (viewport.current) revealChoice(viewport.current);
  }, [completionIndex]);

  return (
    <SharedBorderRow ref={frame} orientation="vertical" overlay="menu" className="pointer-events-auto absolute z-50 w-max min-w-[min(10rem,100%)] max-w-full">
      <SharedBorderRow ref={viewport} framed={false} data-shared-border-cell="" role="listbox" id={`${popupId}-completions`} aria-label={editorName} orientation="vertical"
        className="min-h-0 overflow-y-auto overscroll-contain" onMouseDown={event => event.preventDefault()}>
        {completions.map((item, index) => (
          <button key={`${item.label}-${index}`} {...sharedBorderlessBoxProps}
            type="button" data-shared-border-cell="" role="option" id={`${popupId}-completion-${index}`}
            aria-selected={index === completionIndex} tabIndex={-1}
            className={`flex min-h-6 w-full shrink-0 items-center px-single text-start font-mono text-xs pointer-coarse:min-h-11 ${index === completionIndex ? "bg-accent text-accent-foreground" : "hover:bg-active-base"}`}
            onPointerDown={event => { event.preventDefault(); event.stopPropagation(); }}
            onClick={() => applyCompletion(item)}
          >
            <span className="truncate" title={item.label}>{item.label}</span>
            {item.detail ? <span className="max-w-[45%] truncate ps-single text-muted-foreground" title={item.detail}>{item.detail}</span> : null}
          </button>
        ))}
      </SharedBorderRow>
    </SharedBorderRow>
  );
}

function revealChoice(list: HTMLElement) {
  const active = list.querySelector<HTMLElement>('[aria-selected="true"]');
  if (!active) return;
  const top = active.offsetTop;
  const bottom = top + active.offsetHeight;
  if (top < list.scrollTop) list.scrollTop = top;
  else if (bottom > list.scrollTop + list.clientHeight) list.scrollTop = bottom - list.clientHeight;
}
