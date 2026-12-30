# Remaining held-delete working custody

The retained historical held-delete inventory contained 550 rows: 123 framework rows were handled separately, leaving 427 distinct rows. The pre-read profile pinned the retained row and protected inventories and checked the repository's existing path policy against the pinned `.gitignore`. It identified 359 candidates, 64 rows under excluded private, engine, Git or otherwise unapproved roots, and four protected overlaps. Exclusion covers protected names and their ancestors and descendants. No excluded candidate content was opened.

A same-device, anchored metadata-only profile found 309 regular files totaling 8,560,428 bytes, five absent leaves and 45 uncertain paths. The subsequent bounded capture retained 309 regular working variants totaling 8,560,428 bytes in the private vault `~/.local/share/semio/replica-recovery/g1-m12-20261227-other-delete-working-1023`; its `working.jsonl` maps each durable create-only blob intent and result to its path. Five leaves were sampled absent. Forty-five other candidates produced `FileNotFoundError`; they are unresolved and are not represented as preserved or proven absent. No artifact was retained for those errors. There were no uncertain or unrecorded blob artifacts.

The source index was hashed, without inspecting other Git content, before and after the capture; both reads matched `a0678d9b43b83a00eba0799cd0db4b4f96d2516c581201dc51b85549846cff72`. The `.gitignore` also matched its pinned digest before and after. These checks do not turn individual reads into an atomic worktree snapshot. This evidence concerns historical held deletes and working variants; it does not establish an accepted cut, authorize applying deletes, or cover excluded paths.

The capture uses retained no-follow directory descriptors, same-device checks, stable parent and leaf checks, content hashing, create-only clones, and per-attempt fsynced intent records. It enforces a 16 MiB aggregate artifact cap and a ten-second candidate budget. In the independent Node pass, all 309 retained blobs were rehashed and matched their recorded working digest, size, and intent provenance. No live file was modified.

Evidence runs:

- Scratch capture and negative cases: `20261227T102803843Z-90000-kqzjnb`.
- Metadata-only profile: `20261227T102914575Z-93199-g26y3c`.
- Managed capture `20261227T102808272Z-90182-sx32cw` remained pre-admission and was cancelled with exit 130 before the bounded registered query; no duplicate job was left running.
- Bounded capture: `20261227T102939532Z-94584-6uwsde`.
- Independent Node rehash: `20261227T102944923Z-94879-4vfyxl`.
- Error-class count from the vault manifest: `20261227T102953785Z-95681-bfitsx`.

The reusable ticket inputs are `held-other-delete-profile.ts`, `held-other-delete-metadata.py`, `held-other-delete-custody.py`, `held-other-delete-custody-test.py`, and `held-other-delete-rehash.cjs`. Earlier framework custody and all live state remain untouched. Rechecks and any future resolution of the 45 failed candidates require their own explicit bounded inspection; the capture does not infer a missing path from an exception.
