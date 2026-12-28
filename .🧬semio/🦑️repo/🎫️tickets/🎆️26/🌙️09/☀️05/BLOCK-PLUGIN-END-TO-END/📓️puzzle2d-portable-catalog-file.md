# Portable Block2D catalogs

Block2D offers **Puzzle 2D catalog** in Export and downloads a `.puzzle2d-catalog.json` file. The file carries the same manifest as the live catalog port, including the authored geometry and handle templates. It explicitly sets the existing compatibility importance flag to false, which is the Block rule's unweighted behavior. The exporter caps the file at 256 KiB and checks the receiving catalog collection bounds.

Puzzle2D offers **Import Puzzle 2D Catalog** in the transfer palette. Its browser file picker uses the existing bounded file transport. The retained import work validates the file and drives the same catalog merge as the live `kit:in` port, one row at a time. The merge stages edits until completion, then publishes them as an undoable batch. The separate board import action still owns whole-board loading. The tool registration keeps the host-only picker and artifact edit on their respective publication lanes.

## Verification

- The isolated Rust probe compiled the production Block exporter projection and the Puzzle2D parser and record adapters. It checked the Unicode handle ID, exact geometry, compatibility fields, valid and malformed manifests, BOM handling, duplicate keys, the exact 256 KiB boundary and oversized collections against the neutral fixture and Python checks. Run `20261228T111104928Z-34970-9qwsbk`.
- The production renderer file-dispatch helper preserved the fixture bytes through one page and through a multi-page payload, retained the catalog action through dispatch, and stopped before the final page when cancelled. Run `20261228T111031581Z-31217-m2j20u`.
- The Puzzle2D schema and storage suite passed 79 tests and 2,949 assertions, and the scoped Rust parse and whitespace checks passed in run `20261228T111104927Z-34971-khde1w`.
- The managed native download and mounted import, repeat, refusal, placement, undo and redo tests are queued in run `20261228T110810418Z-18820-mnjsee`. The current Pages publication predates the catalog-file feature.

## Build queue

The Puzzle3D browser build was still live after 3,619 seconds waiting for memory admission. The Block browser build also remained live in the queue. The repo capacity report listed 11 running grants, 10 waiting requests and negative headroom with normal memory pressure. Both the repo blocker-report tool and blocker-list command refused the blocker store with `g1-server staged append size`. This ticket records the queue evidence while the shared blocker store is unavailable. The verified Pages publication remains the runnable release.
