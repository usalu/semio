# Static ingress missing imports

A bounded scan of direct relative literal imports in scheduler, static-task and snapshot trees (`20261228T164245359Z-55202-gqxp0s`) found two production leaves absent alongside the already-owned static-task schema. Test source also contains intentionally unresolved fixture strings; these were not treated as production imports.

Both g1-m21 and g1-m22 returned identical first candidates under ordinary read-only mesh calls (`20261228T164255612Z-55394-051afx`, `20261228T164302367Z-55570-dhd40x`):

- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🎫️generation/🟦️.ts`: SHA-256 `6064fbd41539cb5abe47c5456b4dc5695601a84afe8d4201c7c02e64a8f6986b`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🎯️flow-task/📬️receipt/📁️record/🟦️.ts`: SHA-256 `695e41b32b876d281f3a5091d98ba5fe0e34ec7631c9ba56c1b9b679eff19295`.

The former requires its missing adjacent `🧬️schema/🔣️.json`; both peers returned hash `8833da3964845047a284c14031bcaebd0c178340e0c6e4d77b33bbf6c87ad071` (`20261228T164335103Z-56405-ocoral`, `20261228T164344443Z-56617-2v2xmu`). Other direct literal imports from both peer files resolved live at inspection (`20261228T164331523Z-56326-44fsht`). This is not a full transitive closure or execution proof. Findings were handed to the recovery owner; no source files were written or builds started by this audit.
