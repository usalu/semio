# Lowpoly release route, evening of 28 December 2026

## Why the managed release never finished

This Mac (fleet origin g1-m11) lags behind the fleet. Of 6,790 compiled Rust files, 61 differed from g1-m17, g1-m21 and g1-server: 52 were newer there, 6 newer here and 2 present only here. The last managed run stopped at `ZipEntryDecoder` (E0432), because an older `🎒️zip/🦀️.rs` had won here. The sealed cuts contain changes that had only half arrived:

| State | Problem |
| --- | --- |
| Cut `e1e3a83f005a` (16:16) | byte-reference and document-incarnation changes half arrived; the shell's TypeScript is mixed (188 type errors in 47 files) |
| Live tree and fleet, 21:30 | clipboard refactoring in progress (`ClipboardWriteEffect.attestation`) |
| Cut `754b0f110fc8` (14:47) | only the zip module |

## Base that compiles

Rust framework from `754b0f110fc8`, zip module from g1-m17, lowpoly plugin from `e1e3a83f005a`. First complete component: 22:32, 145,410,215 bytes, 17.5 minutes cold. With the new features (array, knife, boolean, snapping, shortcuts, robustness): 23:18, 3 minutes warm.

## Route

1. `closure-drift.py`, `stage-sources.py`, `stage-base.py`: compare sources and lay them out.
2. `stage-wasm.sh <name>`: component from `~/.lp/stage`.
3. `stage-site.sh <component> <folder>`: page, 80 seconds, 62 MB (159 MB before).
4. `stage-journeys.sh <run> <folder> <en|de> <journeys>`: browser checks.
5. Promote into `~/Documents/lowpoly.semio-tech.com` only after those checks.

Development checks run on `~/.lp/work` through `stage-cargo.sh` (`LAY=1` copies the edited folders in).

## Open at 23:25

- The page does not boot yet: the shell of the 16:16 cut and its helper disagree on the return shape of `browserDocumentAttachmentV1`.
- None of the new Rust tests has run yet.
