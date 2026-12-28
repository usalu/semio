import * as React from "../../⚛️react-port/🟦️.ts";
import { isControlActivationClick, isPlainActivationKey } from "@semio-tech/ui/modules/dom-event-binding";
import type { BlockListPaletteEntry } from "@semio-tech/framework";
import { cn, Collapsible, CollapsibleContent, CollapsibleTrigger, DragHandle, Icon, type IconName, SharedBorderRow, useNativeDragArm, useUiDriverDragSurface } from "@semio-tech/ui-react";

export const PALETTE_DRAG_MIME = "application/x-semio-block-list-block-kind";
const TOUCH_TARGET = "[@media(pointer:coarse)]:min-h-11 [@media(pointer:coarse)]:min-w-11";

/** 🗃️ Consecutive entries of one group, kept in palette order. */
function paletteRuns(palette: readonly BlockListPaletteEntry[]): readonly { readonly group: string | undefined; readonly entries: readonly BlockListPaletteEntry[] }[] {
  const runs: { group: string | undefined; entries: BlockListPaletteEntry[] }[] = [];
  for (const entry of palette) {
    const run = runs[runs.length - 1];
    if (run && run.group === entry.group) run.entries.push(entry);
    else runs.push({ group: entry.group, entries: [entry] });
  }
  return runs;
}

function PaletteGroup({ name, children }: { readonly name: string; readonly children: React.ReactNode }) {
  const headingId = React.useId();
  return (
    <Collapsible defaultOpen role="group" aria-labelledby={headingId} data-shared-border-cell="" className="min-w-0 shrink-0">
      <h3 className="m-0">
        <CollapsibleTrigger id={headingId} data-shared-border-cell="" className={cn("group flex w-full items-center px-2 text-start text-xs font-semibold", TOUCH_TARGET)}>
          <span aria-hidden="true" className="shrink-0 pe-1 group-aria-expanded:rotate-90">›</span>
          <span className="min-w-0 [overflow-wrap:anywhere]">{name}</span>
        </CollapsibleTrigger>
      </h3>
      <CollapsibleContent data-shared-border-cells="">{children}</CollapsibleContent>
    </Collapsible>
  );
}

function PaletteEntryRow({ entry, targetStepId, onAdd }: { readonly entry: BlockListPaletteEntry; readonly targetStepId?: string; readonly onAdd: (stepId: string, kind: string) => void }) {
  const surfaceDrag = useUiDriverDragSurface();
  const { armed, arm } = useNativeDragArm();
  const enabled = targetStepId !== undefined;
  return (
    <SharedBorderRow framed={false}
      draggable={enabled && (surfaceDrag || armed)}
      onDragStart={(event) => {
        if (!enabled) {
          event.preventDefault();
          return;
        }
        event.dataTransfer.setData(PALETTE_DRAG_MIME, entry.blockKind);
        event.dataTransfer.effectAllowed = "copy";
      }}
      className={cn("min-w-0 shrink-0 items-stretch text-xs", TOUCH_TARGET, enabled && surfaceDrag && "cursor-grab active:cursor-grabbing")}
    >
      {!surfaceDrag && enabled ? <DragHandle labelId="ui.tree.drag.transfer" className={TOUCH_TARGET} iconKind="move" onPointerDown={arm} onClick={(event) => event.stopPropagation()} /> : null}
      <div
        role="button"
        tabIndex={enabled ? 0 : -1}
        aria-disabled={!enabled || undefined}
        data-shared-border-cell=""
        className={cn("flex min-w-0 flex-1 items-center px-2 py-1 text-start focus-visible:outline focus-visible:-outline-offset-2 aria-disabled:opacity-50", TOUCH_TARGET)}
        data-block-kind={entry.blockKind}
        data-semio-action="addBlock"
        data-semio-focus={JSON.stringify([targetStepId, entry.blockKind])}
        aria-label={entry.label}
        onClick={(event) => {
          if (targetStepId && isControlActivationClick(event)) onAdd(targetStepId, entry.blockKind);
        }}
        onKeyUp={(event) => {
          if (event.key === " " && isPlainActivationKey(event)) event.preventDefault();
        }}
        onKeyDown={(event) => {
          if (event.defaultPrevented || event.nativeEvent.isComposing || !targetStepId || !isPlainActivationKey(event)) return;
          event.preventDefault();
          if (event.repeat) return;
          onAdd(targetStepId, entry.blockKind);
        }}
      >
        <Icon icon={entry.iconId as IconName} size="small" />
        <span className="min-w-0 [overflow-wrap:anywhere]">{entry.label}</span>
      </div>
    </SharedBorderRow>
  );
}

/** 🗂️ The independently scrollable block choices for the selected step. */
export function BlockPalette({ palette, targetStepId, onAdd }: { readonly palette: readonly BlockListPaletteEntry[]; readonly targetStepId?: string; readonly onAdd: (stepId: string, kind: string) => void }) {
  if (!palette.length) return null;
  return (
    <SharedBorderRow orientation="vertical" className="semio-palette shrink-0">
      <div data-block-palette-scroll="" className="min-h-0 min-w-0 flex-1 overflow-auto overscroll-contain">
        {paletteRuns(palette).map(run => {
          const entries = run.entries.map(entry => <PaletteEntryRow key={entry.blockKind} entry={entry} targetStepId={targetStepId} onAdd={onAdd} />);
          const key = JSON.stringify([run.group, run.entries[0]?.blockKind]);
          return run.group === undefined ? <React.Fragment key={key}>{entries}</React.Fragment> : <PaletteGroup key={key} name={run.group}>{entries}</PaletteGroup>;
        })}
      </div>
    </SharedBorderRow>
  );
}
