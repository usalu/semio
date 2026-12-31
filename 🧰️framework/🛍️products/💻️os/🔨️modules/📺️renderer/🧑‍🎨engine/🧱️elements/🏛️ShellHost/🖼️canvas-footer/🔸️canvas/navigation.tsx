import { SharedBorderRow, SharedBorderRowCell } from "@semio-tech/ui-react";

/** 🧭️ Gives studio and hosted editor navigation the same wrapping chrome. */
export function CanvasNavigationBarV1({ label, breadcrumb, onBack }: { readonly label: string; readonly breadcrumb?: string; readonly onBack: () => void }) {
  return (
    <SharedBorderRow edges={["bottom"]} wrap data-slot="canvas-navigation" className="shrink-0 text-sm text-muted-foreground">
      <button data-shared-border-cell="" type="button" className="min-h-11 min-w-0 max-w-full px-single text-start whitespace-normal [overflow-wrap:anywhere] hover:bg-muted/40 hover:text-foreground focus-visible:outline-2 focus-visible:-outline-offset-2" onClick={onBack}>
        <span aria-hidden="true" className="inline-block rtl:rotate-180">←</span> {label}
      </button>
      {breadcrumb && (
        <SharedBorderRowCell className="max-w-full flex-1">
          <span className="min-w-0 [overflow-wrap:anywhere]">{breadcrumb}</span>
        </SharedBorderRowCell>
      )}
    </SharedBorderRow>
  );
}
