import { ContextMenuChrome, MenuSurfaceContext } from "@semio-tech/ui/elements/ContextMenu/chrome";
import { cn } from "@semio-tech/ui/modules/class-name-composition";
import { interactiveHoverClass } from "@semio-tech/ui/modules/interaction-presentation";
import { reactHostPort } from "@semio-tech/ui/elements/Ports/react";
import * as React from "react";
import { useWindowContentDeadLineInset, windowContentDeadLineScrollClass } from "@semio-tech/ui/elements/WindowContentDeadLine";

/** 🪧️ Uppercase shell section title — element gray at rest. */
export const shellChromeSectionTitleClassName = "text-2xs font-semibold uppercase tracking-wide text-element";

/** 📏️ Multi-tab controls cap — chip glass only; U-gap stays a clear punch-through. */
export const windowControlsCapActiveSplitClass = "relative flex shrink-0 items-stretch border-0 bg-transparent text-element";

ContextMenuChrome.displayName = "ContextMenuChrome";

/** 🪟️ Window chrome icon button — element gray by default, emphasize on hover. */
export const windowChromeControlButtonClass = cn("flex size-medium items-center justify-center border-0 bg-transparent transition-colors", interactiveHoverClass);

export { windowEngagementMaxWidthPx } from "@semio-tech/ui/modules/window-measures";

/** 🚧️ Scroll surface that keeps window content below floating chrome and preserves explicit edgeless layouts. */
export const ChromeAwareWindowScrollSurface = reactHostPort.forwardRef<HTMLDivElement, React.ComponentPropsWithoutRef<"div">>(({ className, children, ...props }, ref) => {
  const scrollerRef = reactHostPort.useRef<HTMLDivElement | null>(null);
  const setScrollerRef = reactHostPort.useCallback(
    (node: HTMLDivElement | null) => {
      scrollerRef.current = node;
      if (typeof ref === "function") ref(node);
      else if (ref) ref.current = node;
    },
    [ref],
  );
  useWindowContentDeadLineInset(scrollerRef);
  const id = reactHostPort.useId();
  const surface = reactHostPort.useMemo(() => ({ id, ref: scrollerRef }), [id]);
  const boundary = "data-window-focus-boundary" in props;
  return (
    <div ref={setScrollerRef} data-window-focus-owner={boundary ? id : undefined} data-slot="window-dead-line-scroll" className={cn("min-h-0 min-w-0 overflow-auto", windowContentDeadLineScrollClass, className)} {...props}>
      {boundary ? <MenuSurfaceContext.Provider value={surface}>{children}</MenuSurfaceContext.Provider> : children}
    </div>
  );
});
ChromeAwareWindowScrollSurface.displayName = "ChromeAwareWindowScrollSurface";

/** 🔖️ Labelled icon action in window rail chrome bars (options + action). */
export const windowRailChromeLabelActionClass = cn("flex h-medium w-auto items-center justify-center border-0 bg-transparent text-element px-single gap-single", interactiveHoverClass);

/** ⏯️ Toggle sized to fill the measure tree row (active fill spans full width). */
export const windowMeasureToggleClass =
  "!w-full min-w-0 max-w-full [&_[data-slot=toggle-group-item]]:!flex-1 [&_[data-slot=toggle-group-item]]:min-w-0 [&_[data-slot=toggle-group-item]]:max-w-full [&_[data-slot=toggle-group-item]]:!aspect-auto [&_[data-slot=toggle-group-item]]:!shrink [&_[data-slot=inline-label]]:min-w-0 [&_[data-slot=inline-label]]:truncate";

/** 🪆️ Dense toggle row for nested measure groups (shorter control chrome). */
export const windowMeasureToggleCompactClass =
  "[&_[data-slot=toggle-group]]:h-small [&_[data-slot=toggle-group-item]]:min-h-0 [&_[data-slot=toggle-group-item]]:py-tiny [&_[data-slot=toggle-group-item]]:px-single [&_[data-slot=inline-label]]:!text-tiny";
