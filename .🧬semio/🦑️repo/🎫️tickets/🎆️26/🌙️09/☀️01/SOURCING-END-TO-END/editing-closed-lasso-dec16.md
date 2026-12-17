# Editing Closed Lasso — 16 December

The first bilingual focused browser attempt ran the full rectangle predecessor successfully in both locales. The following lasso case timed out in its setup, before any lasso drag, while waiting for the Rectangle radio (`20261216T013524899Z-57119-fthhe2`, `🗑️generated/editing-lasso-closed-dec16/editing.json`). The predecessor leaves Select active; the setup blindly pressed the already-armed button and closed its options.

The fixture now checks the utility button’s pressed state and the radio’s actual visibility and checked state, toggling only as necessary. The original closed pointer path, rectangle/lasso exact selection checks, Curated and Preview assertions are unchanged. A new bilingual replay is queued under a 768 MB capacity grant; the browser result is pending.

The state-aware replay passed all four observed steps, rectangle predecessor and closed-loop lasso in both English and German (`20261216T013830380Z-55933-lnw51t`). The rectangle selected `beam-kvh-c24` and `beam-steel-ipe200`; the closed lasso selected only `beam-kvh-c24`. Pool, Curated and Preview assertions passed, each step recorded no faults, and both captured console logs were empty. Evidence: `🗑️generated/editing-lasso-setup-dec16/editing.json`.
