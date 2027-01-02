import { useId, useLayoutEffect, useRef, useState, type HTMLAttributes, type ReactElement } from "react";

const axes = { vertical: "scrollTop", horizontal: "scrollLeft" } as const;
const orientations = ["vertical", "horizontal"] as const;

/** 📜️ A native scroll viewport with a persistent, draggable scrollbar wherever the OS reserves no gutter. */
export function ScrollPane({ as: Tag = "div", children, id, tabIndex, ...props }: HTMLAttributes<HTMLElement> & { readonly as?: "div" | "form" }): ReactElement {
  const key = useId();
  const viewport = useRef<HTMLElement | null>(null);
  const content = useRef<HTMLDivElement>(null);
  const thumbs = useRef<Record<keyof typeof axes, HTMLInputElement | null>>({ vertical: null, horizontal: null });
  const [ranges, setRanges] = useState({ vertical: 0, horizontal: 0 });
  const paneId = id ?? key;

  useLayoutEffect(() => {
    const node = viewport.current!;
    let timer: ReturnType<typeof setTimeout>;
    const measure = (): void => {
      const css = getComputedStyle(node);
      const vertical = /auto|scroll/u.test(css.overflowY) && node.scrollHeight > node.clientHeight + 1;
      const horizontal = /auto|scroll/u.test(css.overflowX) && node.scrollWidth > node.clientWidth + 1;
      node.toggleAttribute("data-scroll-overflow", vertical || horizontal);
      if (tabIndex === undefined) {
        if (vertical || horizontal) {
          if (node.getAttribute("tabindex") !== "0") node.tabIndex = 0;
        } else node.removeAttribute("tabindex");
      }
      if (!vertical && !horizontal) node.removeAttribute("data-scroll-active");
      const inlineBorders = (parseFloat(css.borderLeftWidth) || 0) + (parseFloat(css.borderRightWidth) || 0);
      const blockBorders = (parseFloat(css.borderTopWidth) || 0) + (parseFloat(css.borderBottomWidth) || 0);
      const overlayY = vertical && node.offsetWidth - node.clientWidth - inlineBorders < 1;
      const overlayX = horizontal && node.offsetHeight - node.clientHeight - blockBorders < 1;
      const next = { vertical: overlayY ? node.scrollHeight - node.clientHeight : 0, horizontal: overlayX ? node.scrollWidth - node.clientWidth : 0 };
      setRanges((old) => old.vertical === next.vertical && old.horizontal === next.horizontal ? old : next);
      if (overlayY || overlayX) {
        node.style.setProperty("--staffage-scroll-height", node.clientHeight + "px");
        node.style.setProperty("--staffage-scroll-width", node.clientWidth + "px");
      }
      if (overlayY) node.style.setProperty("--staffage-scroll-thumb-y", Math.max(24, node.clientHeight ** 2 / node.scrollHeight) + "px");
      if (overlayX) node.style.setProperty("--staffage-scroll-thumb-x", Math.max(24, node.clientWidth ** 2 / node.scrollWidth) + "px");
    };
    const scroll = (): void => {
      for (const orientation of orientations) {
        const thumb = thumbs.current[orientation];
        if (thumb === null) continue;
        thumb.value = String(node[axes[orientation]]);
        thumb.setAttribute("aria-valuenow", thumb.value);
      }
      if (!node.hasAttribute("data-scroll-overflow")) return;
      node.setAttribute("data-scroll-active", "");
      clearTimeout(timer);
      timer = setTimeout(() => node.removeAttribute("data-scroll-active"), 450);
    };
    measure();
    const observer = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(measure);
    observer?.observe(node);
    observer?.observe(content.current!, { box: "border-box" });
    node.addEventListener("scroll", scroll, { passive: true });
    return () => {
      observer?.disconnect();
      node.removeEventListener("scroll", scroll);
      clearTimeout(timer);
    };
  }, [tabIndex]);

  return (
    <Tag {...props} id={paneId} ref={(el: HTMLElement | null) => { viewport.current = el; }} data-staffage-scroll="" tabIndex={tabIndex}>
      {ranges.vertical > 0 || ranges.horizontal > 0 ? (
        <div data-scroll-overlay="">
          {orientations.map((orientation) => ranges[orientation] > 0 ? (
            <input key={orientation} type="range" role="scrollbar" ref={(input) => { thumbs.current[orientation] = input; }} aria-controls={paneId} aria-label={props["aria-label"]} aria-labelledby={props["aria-labelledby"]} aria-orientation={orientation} aria-valuemin={0} aria-valuemax={ranges[orientation]} aria-valuenow={viewport.current?.[axes[orientation]] ?? 0} min={0} max={ranges[orientation]} defaultValue={viewport.current?.[axes[orientation]] ?? 0} onChange={(event) => { viewport.current![axes[orientation]] = Number(event.currentTarget.value); }} />
          ) : null)}
        </div>
      ) : null}
      <div ref={content} data-scroll-content="">{children}</div>
    </Tag>
  );
}
