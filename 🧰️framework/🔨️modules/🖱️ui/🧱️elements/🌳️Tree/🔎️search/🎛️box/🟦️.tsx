import * as React from "react";
import { useLabel, useLabelFormatter } from "../../../🏷️Label/🟦️.tsx";

/** 🔎️ The search field above a tree: Escape clears it first, ArrowDown enters the rows, and the hit count is announced. */
export function TreeSearchBox({ query, hits, onChange, onEnterRows }: { readonly query: string; readonly hits: number | undefined; readonly onChange: (query: string) => void; readonly onEnterRows: () => void }) {
  const label = useLabel("ui.host.treeSearch");
  const none = useLabel("ui.host.treeSearchNone");
  const count = useLabelFormatter("ui.host.treeSearchCount");
  return (
    <div data-slot="tree-search" className="w-full min-w-0 p-single">
      <input
        type="search"
        role="searchbox"
        aria-label={label}
        placeholder={label}
        value={query}
        className="w-full min-w-0 rounded border bg-transparent px-single text-xs"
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
      <div role="status" aria-live="polite" data-slot="tree-search-status" className={hits === 0 && query.trim() !== "" ? "px-single pt-single text-xs" : "sr-only"}>
        {query.trim() === "" || hits === undefined ? "" : hits === 0 ? none : count({ count: hits })}
      </div>
    </div>
  );
}
