# Immutable Native Test Audit

`repo stage cargo <stage> --store=shared --configuration=prototype -- test …` runs through the original repo Cargo door with a managed writable stage overlay. Its manifest is mapped into that overlay and Cargo writes remain there. The overlay is synchronized from the live checkout and stage, so it does not prove execution against the retained f2e0 cut.

`runRepositoryCargoTestExecutableV1` provides a closed test selection, locked offline Cargo, compiler capacity and storage custody, and pins the resulting executable. Its test calls the executable immutable; it does not prove immutable source inputs. It receives a workspace but no separately held snapshot source root or prepared writable overlay.

The repository Cargo dependency-input interface already accepts a snapshot `sourceRoot` and skips refreshing its lock; stale captured locks are refused. No inspected public normal native test route joins this boundary, prepared generated outputs, exact cut identity, and a bounded compiler storage reservation.

A sound schema-first extension should carry an Original-issued exact test selection, held and verified source identity, a private prepared writable overlay for generated inputs and locks, and a bounded admitted compiler storage allocation. Verify source bytes stay unchanged, typed refusal for stale captured locks or insufficient space, identity propagation, and an actual selected test under the genuine Original. Do not equate a live-refreshed land overlay with the f2e0 cut.
