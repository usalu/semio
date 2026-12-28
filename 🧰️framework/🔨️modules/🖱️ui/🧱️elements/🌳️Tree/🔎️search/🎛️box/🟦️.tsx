import * as React from "react";
import { SharedBorderRow } from "../../../🪢️SharedBorderRow/🟦️.tsx";
import { useLabel, useLabelFormatter } from "../../../🏷️Label/🟦️.tsx";

/** 🔎️ The search field above a tree: Escape clears it first, ArrowDown enters the rows, and the hit count is announced. */
export function TreeSearchBox({ query, hits, onChange, onEnterRows }: { readonly query: string; readonly hits: number | undefined; readonly onChange: (query: string) => void; readonly onEnterRows: () => void }) {
  const label = useLabel("ui.host.treeSearch");
  const none = useLabel("ui.host.treeSearchNone");
  const count = useLabelFormatter("ui.host.treeSearchCount");
  const empty = hits === 0 && query.trim() !== "";
  return (
    <SharedBorderRow data-slot="tree-search" orientation="vertical" className="w-full shrink-0">
      <input
        type="search"
        role="searchbox"
        aria-label={label}
        placeholder={label}
        value={query}
        data-shared-border-cell=""
        className="min-h-[var(--size-workbench)] w-full min-w-0 bg-transparent px-single text-xs focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring pointer-coarse:min-h-11"
        onChange={(event) => onChange(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === "Escape") {
            if (query === "") return;
            event.preventDefault();
            event.stopPropagation();
            onChange("");
            return;
          }
          event.stopPropagation();
          if (event.key === "ArrowDown") {
            event.preventDefault();
            onEnterRows();
          }
        }}
      />
      <div role="status" aria-live="polite" data-slot="tree-search-status" data-shared-border-cell={empty ? "" : undefined} className={empty ? "px-single py-single text-xs" : "sr-only"}>
        {query.trim() === "" || hits === undefined ? "" : hits === 0 ? none : count({ count: hits })}
      </div>
    </SharedBorderRow>
  );
}
