# Projection Capture Close

Projection capture retains its original Source binding. The instance maintenance source close path must drain the projection owner before releasing that Source. Birth and ready retirement explicitly require the matching Source. Mounted worker retirement must finish before its receipt and Store authority are released; acknowledgement and cancellation need to coordinate that worker with owner retirement.

The current reserved mount phases read their verb, job and completion from `ReservedPreparation`; projection requires its own funded handoff before entering those phases. The current projection app call references an absent `advance_original_projection_capture` method.

## Wiring recovery

The live envelope root had lost all three projection module registrations while its `EnvelopeJobs` fields and constructor, the separate module files, docs facade reexport and app caller remained. The root registrations were restored. The live dispatch also lacked the projection producer and phase-7 receipt binding and installation. Their prior source was recovered from `.cache/f/lost/1797466447344-000000-g1-m07`; the producer matches the preserved rustfmt output in run `20261216T232629471Z-56840-b4del6`. Only those two bridges were restored to the current dispatch. `repo limits` reported no boundary issues for either changed source; rustfmt parsed both and reported existing formatting differences. Native typecheck, fixture execution and forced-close behavior remain unverified.

The live envelope root subsequently retained private `projection_owner` and `projection_output` modules and public `projection_mount`; only mount is exported by the docs facade. The producer and receipt bridge also remained present. An audit requiring all three to say `pub mod` would incorrectly report the two private implementation modules missing. Cut `812b285e9040` was not independently located in a bounded cache inspection.
