# 🔎️ Every Published Component Model Withheld: "Exact Complete Model Roster Required" (2026-12-06)

## Symptom

Note-actions flows 2 and 3 (after note rebuild 12) failed in the same way:

- Every plugin call answered `PLUGIN_UNAVAILABLE` with `cause: model-missing` ("the launcher is preparing it, retry in a moment") for the whole 14-minute retry window.
- The server's stderr:

```text
[semio-os-mcp] component model of gis withheld until republished: Exact complete model roster required
[semio-os-mcp] component model of note withheld until republished: Exact complete model roster required
[semio-os-mcp] component model of stdio withheld until republished: Exact complete model roster required
[semio-os-mcp] component model of stdio-text withheld until republished: Exact complete model roster required
[semio-os-mcp] building the component model of plugin note
```

- The server's own preparation of the note model (a component build) never finished within a flow, and was cancelled when the flow ended.

## Cause

A peer's uncommitted change at 2026-12-06 11:00 adds a host-guest contract identity record (`HOST_GUEST_CONTRACT_RECORD_FILE`) to every component model publication:

- **Writer:** `🔌️plugin/📦️model/🟦️.ts` publishes the record beside the descriptor, receipt and sources.
- **Reader:** `🔌️plugin/📦️model/👓️reading/🟦️.ts` requires it in the exact file roster, and folds it into the generation name.

Every model on disk was published by tooling pinned before 11:00, so none of them carries the record:

- gis, 2026-12-05 15:38;
- stdio-text, 17:46;
- stdio, 13:49;
- note, from rebuild 12, published 2026-12-06 12:01, with tool code pinned at its start (about 07:50).

The reader therefore withholds all four, and the server falls back to building them itself.

GIS rebuild 9 had pinned its tool code before 11:00 as well. It would have published another model without the record, so I stopped it.

## Fix Here

All four components are rebuilt with the current tooling, using the launcher rebuilt from source (see [🔎️launcher-binding-receipt-drift.md](🔎️launcher-binding-receipt-drift.md)). Compiled units come from the unit cache. Two chains run:

- note, then stdio-text;
- gis, then stdio.

## Long-Term Fix

A change to the model publication format invalidates every published model on every machine. Without notice, that costs one full component rebuild per plugin:

- **Version the publication.** The reader should name the cause, for example "published by format N, reader needs N+1: republish", instead of "Exact complete model roster required".
- **Republish without recompiling.** Adding a metadata record should not need a component build. A republish step that adds the record to the existing wasm, receipt and sources would turn hours into seconds.
- **Release-gate format changes** with an automatic republish of the retained models.
