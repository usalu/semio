# Shell label alignment — 2026-12-31

The schema now declares the existing tree.tabsAll label and ui.host.fileCancelling; the latter has English and German strings with the caller's {{name}} substitution. The document-switch contract includes cancelling in both languages. The DocumentLibrary word schema now includes openingProgressExtent ({done}, {total}) and openingProgressWork ({done}), matching the localized-number caller. Both JSON contracts parse and the four new progress/cancellation labels have English and German text.

The production scoped TypeScript rerun 20261231T161251388Z-69680-fm3t2z no longer reports the five localization errors from 20261231T161030071Z-63833-il53zj. It exits 2 on a separate current error: analytic/🟦️.ts:9 imports sectionSphere which sphere/🟦️.ts does not export. The coordinator was notified.

The later run 20261231T162630368Z-9107-ckaww2 found tabsAll missing again. The assembled i18n module directly imports the authored shell-chrome TS objects; it is not generated JSON. Both English and German entries had disappeared from that source in the shared worktree and were restored. Scoped rerun 20261231T162809334Z-13983-e6nh0g was submitted under managed capacity.
The rerun completed with exit 0.
