import { cn, SharedBorderRow, type SharedBorderRowProps } from "@semio-tech/ui-react";

type WorldStatusRailProps = SharedBorderRowProps & { readonly floating: boolean };

/** 🪟 Groups World loading and compute status along the available window edge. */
export function WorldStatusRail({ floating, className, ...props }: WorldStatusRailProps) {
  return (
    <SharedBorderRow
      {...props}
      orientation="vertical"
      overlay={floating ? "chip" : undefined}
      data-slot="world-view-overlay-rail"
      className={cn(
        "min-w-0 [&:not(:has(>[data-world-status-row]))]:invisible",
        floating && "pointer-events-none absolute z-40 max-w-full",
        className,
      )}
    />
  );
}

/** 📶 Places feedback and its controls in one shared-border row. */
export function WorldStatusRow({ className, ...props }: SharedBorderRowProps) {
  return <SharedBorderRow {...props} framed={false} data-shared-border-cell="" data-world-status-row="" className={cn("min-w-0 text-xs", className)} />;
}

export const worldStatusActionClass = "pointer-events-auto min-h-11 shrink-0 px-single hover:bg-highlight focus-visible:ring-inset focus-visible:ring-2 focus-visible:ring-focus";
