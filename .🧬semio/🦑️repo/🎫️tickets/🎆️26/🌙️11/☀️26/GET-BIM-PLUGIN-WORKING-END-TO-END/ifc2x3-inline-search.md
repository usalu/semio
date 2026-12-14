# Inline Part21 ordered-ID search

The `🗑️generated/ifc2x3-inline-search` stage follows `ifc2x3-inline-bytes`, with normalized `updates.json` SHA-256 `1f6ca6166f82b84e900c4f4e888c2c2c7b023d54f2616bc2ba9afb9748964a55`. Each update records the unchanged live original, exact predecessor and postimage.

The common Part21 `Part21IdSearch` owns its fixed binary-search progress inline and examines at most one instance per turn. The real IFC2X3 frontier uses it after its existing strict ordered-ID pass. A changed list length refuses the frontier, but length equality is not source identity: the caller still owns immutable source and ordering proof. IFC-specific error and phase decisions remain local. This is not a full inline provider owner, a paid heap frame, or a mounted export.

The language-neutral fixture's found, missing and empty results pass Python's independent `bisect` implementation. Authored Rust tests cover found, missing and changed length but remain uncompiled and unrun. Tree-sitter parsing with positive/negative controls reported no syntax errors in both files (`20261212T081525046Z-40189-ysetqj`), not Rust type checking. Prior third-party IfcOpenShell decoded the same nested reference fixture, as recorded in `ifc2x3-partial-frontier.md`; it does not execute this successor. No Cargo build or live source edit was performed.
