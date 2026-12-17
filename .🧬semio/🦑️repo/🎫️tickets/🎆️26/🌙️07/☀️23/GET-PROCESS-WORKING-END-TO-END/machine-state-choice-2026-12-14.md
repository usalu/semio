
## Root fix: provisioned means an image set (2026-12-14, second pass)

Cause: `provisioned` was "`<checkout>/.cache/b` is a directory". One hung exec probe made `choose` return `default` and write a fresh marker, although the default directory (`state/3f08bbea`) held no images; every later launch trusted the marker for 24 h.

Model (in `🏠️machine-state`, schema `Protection.images`, TS `machineStateChooseV1` and Rust `choose` twins):
- `machineStateImageSetV1` / `image_set`: an image set is a folder `b/<id>` holding both `image.json` and `fixed.dmg` as files. `provisioned` (checkout) and the new fact `relocated` (default directory) use it. Pure vectors: `provisioned` rows of `🧫️fixtures/protection.json` (TS fs test, TS pure test, Rust, Python oracle).
- A fresh marker counts only while `relocated`; otherwise it is treated as stale, so the probe runs and an ok probe clears it.
- Hung probe: `relocated` -> default, marker write, notice (as before). Not relocated -> checkout stays, marker cleared, notice text `kept` ("repo doctor --fix relocates the image set"). Nothing is remembered, so a one-off hang heals on the next launch. Vectors: `🧫️fixtures/decision.json` (8 new cases, new fact `relocated`).
- The stale `state/3f08bbea` (no image set, no fresh marker after the fix) is never chosen. Its fresh marker is cleared on the next launch; afterwards `orphan-state-roots` retires it by its age rule (marker pointer no longer keeps it). Not deleted by me.
- Relocation by moving the image folders (detach idle images, rename `.cache/b/<id>` to `<default>/b/<id>`) flips the choice by itself because the choice derives from image presence.

Not done: the doctor rule and repair. `repo doctor`'s core is Rust with a frozen byte-for-byte `📄️oracle.json` (no TS generator left), `🔣️policy.json` was being edited by peers, so a new rule/repair/fixture could not be added safely here.

Verification: `repo test-file` on `🛡️protection.test.ts` and `🎚️placement.test.ts` passed (45 and 3 tests, including the Python oracle and the new hung-probe test). The Rust twin (`image_set`, `choose`, vectors `state_image_set_vectors`, `state_choice_decision_vectors`) is written but NOT run: the installed repo is stale and `repo run repo-mcp:install` exits 75 (waits for a quiet tree; peers keep editing `🩺️doctor/🔣️policy.json` within 180 s). Re-run `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-framework-process-machine-state state_` after the install succeeds.
