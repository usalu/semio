# IFC native schema reference reuse performance

An admission walk now holds a bounded operation-local map of parsed schema reference syntax. Each entry contains URI, pointer keys and the known native integer branch tag. The validator still resolves the live schema target and checks every native object, literal, numeric domain and reference. The map stores no IFC source data or admission result. The progress sequence and numeric domains remained unchanged in focused tests.

Ten interleaved direct Bun capture attempts on original Infra-Landscaping had equal outputs and phase counts in `20261229T190927689Z-41651-lhhbji`. Baseline median was 653.7 ms and candidate 505.8 ms under concurrent machine activity. Every run emitted 925,873 owned-copy, 924,688 native-admission and 258,123 graph-validation events.

The browser comparison in `20261229T191032102Z-43169-fqey2n` used fresh Chromium 156.0.8078.4 pages and authenticated eight-file R231 baseline `954d1fe9bb43c79f0db0cb4d3125919cc9888bb772ec720eb7683ccb2149dee9` and isolated candidate `f94f084cd683da6ab4352a7615133995c98fb52aeb73fb43b7ba34104eae912c`. The official IFC digest was `378f25564c4fc969225370e322e8ec0d16ce52239e68dd5572e4681879e33fca`. Each of ten images retained 42,643 nontransparent pixels, exact raster digest `13e10093e5cc0256d3ea0bd24dffa5e6086dcfbc4d096bc27e5f693875cdc45b` and the same one-diagnostic Ready state.

| Measurement | Baseline median and range | Candidate median and range |
| --- | --- | --- |
| Ready | 1,589 ms (1,551 to 1,664) | 1,554 ms (1,510 to 1,593) |
| Stable render | 1,638 ms (1,602 to 1,703) | 1,600 ms (1,551 to 1,625) |

All five adjacent matched pairs favored the candidate for a stable render. Ranges overlap and measurements cover one official file and local environment. The browser pipeline timings include input automation and render publication.

Eleven neutral vectors cover accepted and rejected references across snapshot, mutation, diff and application schema roots. Ajv agreed with the original and candidate native graphs, including local and cross-document pointer routes. The separate cancellation test matched exact errors and progress prefixes. The twelve tests and 36 assertions passed in `20261229T191241172Z-47018-lnsqjt`. The byte-verified R232 includes this source postimage `749f232865983b0ae2dfc9f66feb7adc508493fd3aea6a09386af610268d0de4`. [R232 release](ifc-r232-release.md)

The later exact integrated R232 versus R231 run reversed the paired order in `20261229T191852388Z-65482-dhf6by`. Median Ready was 1,571 ms versus 1,535 ms, and stable render 1,620 ms versus 1,576 ms. R232 finished first in all five pairs. All ten integrated images had the same raster digest and diagnostic as above.
