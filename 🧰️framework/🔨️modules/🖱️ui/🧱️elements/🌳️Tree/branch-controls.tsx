import * as React from "react";
import { useFlow } from "../../🔨️modules/🧭️flow-direction-context/🟦️.tsx";
import { cn } from "../../🔨️modules/🏷️class-name-composition/🟦️.ts";
import { useLabel } from "../🏷️Label/🟦️.tsx";
import { ChevronLeftIcon, ChevronRightIcon } from "../🔣️Icons/🟦️.tsx";
import { SharedBorderRow } from "../🪢️SharedBorderRow/🟦️.tsx";
import { TreeContext } from "./📏️row-alignment/🟦️.tsx";
import { treeFoldChevronIcon } from "./🎨️chrome/🟦️.tsx";
import type { TreeBranchProps } from "./🧩️props/🟦️.ts";

/** 🌿️ A named fold control shared by standard, sortable and control rows. */
export function TreeDisclosure({ open, onChange, labelledBy, iconClassName }: {
  open: boolean;
  onChange: (open: boolean) => void;
  labelledBy: string;
  iconClassName?: string;
}) {
  const { direction = "down" } = React.useContext(TreeContext);
  const { inline } = useFlow();
  const Chevron = treeFoldChevronIcon(direction, inline, open);
  return (
    <button type="button" aria-labelledby={labelledBy} aria-expanded={open} className="shrink-0 p-0 border-0 bg-transparent cursor-foldable"
      onClick={event => {
        event.preventDefault();
        event.stopPropagation();
        onChange(!open);
      }}>
      <Chevron className={cn("size-small shrink-0", iconClassName)} />
    </button>
  );
}

/** 🪾️ A single shared frame for navigating alternative branches without folding the row. */
export function TreeBranchNavigation({ branchCount = 0, activeBranchIndex = 0, onBranchChange }: TreeBranchProps) {
  const { inline } = useFlow();
  const previous = useLabel("ui.tree.previousBranch");
  const next = useLabel("ui.tree.nextBranch");
  const step = (delta: -1 | 1) => {
    const target = activeBranchIndex + delta;
    const Icon = (delta === -1) === (inline === "ltr") ? ChevronLeftIcon : ChevronRightIcon;
    return (
      <button type="button" data-slot={delta === -1 ? "tree-branch-prev" : "tree-branch-next"} data-shared-border-cell=""
        aria-label={delta === -1 ? previous : next} disabled={!onBranchChange || target < 0 || target >= branchCount}
        className="flex min-w-medium shrink-0 items-center justify-center p-0 border-0 bg-transparent cursor-selectable hover:bg-hover-interactive-fill disabled:opacity-30 disabled:cursor-default"
        onClick={event => {
          event.stopPropagation();
          onBranchChange?.(target);
        }}>
        <Icon className="size-tiny text-muted-foreground" />
      </button>
    );
  };
  return (
    <SharedBorderRow as="span" dir={inline} data-slot="tree-branch-nav" className="shrink-0 min-h-medium" onClick={event => event.stopPropagation()}>
      {step(-1)}
      <span data-slot="tree-branch-indicator" data-shared-border-cell="" aria-live="polite" className="flex items-center px-single text-2xs text-muted-foreground tabular-nums select-none">
        {activeBranchIndex + 1}/{branchCount}
      </span>
      {step(1)}
    </SharedBorderRow>
  );
}
