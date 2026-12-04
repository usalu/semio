# Managed CAD Three-Format Export

The managed bilingual I/O session now runs the existing real Save Current STEP, OBJ and STL sequence. It selects the Shape tab and checks the full visible Shape instance and mesh data before and after each export, so the independently parsed OBJ and STL witnesses are compared for the same unchanged scene. STEP uses the existing exchange-envelope and topology witness; STL and OBJ use the existing Three.js parsers and compare triangle counts and bounds. These checks do not claim exact STL and OBJ triangle geometry equality.

The exact canonical roster now contains 68 checks, 34 in each locale, including the three named exports per locale. The roster law rejects each missing export independently; its 13 tests and the roster custody test passed. The schema-first scenario vectors were validated with Ajv; nine import/STEP fixture tests and eight export artifact checks passed. SQLite independently counted the roster, and the changed TypeScript parsed. These are authored and focused fixture checks, not browser execution.

At inspection the labeled warm producer and follower were still live; the follower was waiting for producer retirement. Its continuation and browser commands load the current scripts and roster after admission. No browser or build was launched.
