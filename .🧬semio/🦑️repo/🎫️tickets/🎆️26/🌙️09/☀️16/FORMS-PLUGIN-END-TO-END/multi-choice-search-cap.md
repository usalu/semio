# Multi-choice search after thirty selections

The Try renderer caps choices at 30 and formerly filled that entire capacity with selected choices before considering the search. With 40 choices and the first 30 selected, searching for uniquely labeled choice 31 could never expose it. The Try search node is `forms-try.<question-id>.filter` and is labelled “Search choices” / “Auswahl durchsuchen”.

The multi-choice search now includes selected choices only when their labels match the filter; an empty filter continues to include them. Single-choice selection retains the previous always-visible behavior. The language-neutral fixture `✍️answering/🧪️tests/🧫️fixtures/🔣️choice-search.json` and native renderer regression cover searching an unselected and selected item after 30 selections, plus the single-choice case. The native regression has not run: an attempted bounded standalone Rust execution timed out at admission. Existing TypeScript answering tests pass (9 tests, run 20261226T210942022Z-80744-717p93), but do not execute the renderer. The separate served Chromium journey is owned by the parent.

Search still caps results at 30; identical labels or a query matching more than 30 selected entries may continue to hide additional matches. This change addresses the ordinary case in which a user searches by a distinctive label, not a general choice pagination design.

## Paged Try results

Try now uses the existing private per-question offset facet and localized list controls to page 16 filtered choices in authored order. A selected single choice is pinned if off-page; Viewer continues its original choice and budgeting path. The Try page cost includes four additional nodes for the paging toolbar. Empty filters avoid lowercase label allocation, and filtered result text reports match counts including zero in both languages. Filter changes clamp the retained offset to the last available page.

The neutral fixture includes three page boundaries over 40 matching choices. The source fixture checks page order, changed selection, previous/next availability, filtering after an out-of-range retained offset, no results in English and German, and the off-page single selection. The fixture boundaries pass an independent JavaScript array check (run 20261226T211547944Z-47890-jgf6u9). This is not a native renderer execution: native and served browser verification remain gated.
