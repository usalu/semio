import { cn, SharedBorderRow, type SharedBorderRowProps } from "@semio-tech/ui-react";
import { surfaceControlProps } from "../../🛠️ShellHelpers/🎛️surface-controls/🟦️.ts";

type WorldStatusRailProps = SharedBorderRowProps & { readonly floating: boolean };

/** 🪟 Groups World loading and compute status along the available window edge. */
export function WorldStatusRail({ floating, className, style, ...props }: WorldStatusRailProps) {
  return (
    <SharedBorderRow
      {...surfaceControlProps}
      {...props}
      orientation="vertical"
      overlay={floating ? "chip" : undefined}
      data-slot="world-view-overlay-rail"
      scrollable={{
        frameClassName: cn("min-w-0 [&:not(:has([data-world-status-row]))]:hidden", "max-h-[50%]", floating && "pointer-events-none absolute z-40"),
        frameStyle: style,
      }}
      className={cn("min-w-0", className)}
    />
  );
}

/** 📶 Places feedback and its controls in one shared-border row. */
export function WorldStatusRow({ className, ...props }: SharedBorderRowProps) {
  return <SharedBorderRow {...props} framed={false} data-shared-border-cell="" data-world-status-row="" className={cn("min-w-0 text-xs", className)} />;
}

export const worldStatusActionClass = "pointer-events-auto min-h-11 min-w-11 shrink-0 px-single hover:bg-highlight focus-visible:ring-inset focus-visible:ring-2 focus-visible:ring-focus";
