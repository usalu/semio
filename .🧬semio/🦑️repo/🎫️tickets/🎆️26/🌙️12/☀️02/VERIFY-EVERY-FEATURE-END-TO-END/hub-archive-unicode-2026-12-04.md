# Hub Archive Unicode Path — 4 December 2026

The live backup drill had reached graph inventory, not a Hub round. The launcher enforces clean graceful termination: its child close handler records a failure for a nonzero exit or signal, and `stopLocalHubV1` throws it before archiving.

On Windows, the platform bsdtar 3.7.7 failed to open an absolute archive path with emoji ancestors, displaying those characters as question marks. The drill's source and restore roots are issued diagnostics descendants of the workspace, whose path can contain Unicode. The drill now addresses its archive and data roots relative to each child command's issued diagnostics working directory and refuses different-volume paths.

The language-neutral argument cases passed one Bun test and five assertions, checked against Ajv and SQLite. A separate real bsdtar fixture under an emoji-containing ticket path archived and restored four byte-identical files, including an emoji filename, an empty file, and a closed SQLite database. SQLite confirmed restored integrity, the two seeded events, and a subsequent write. Its generated files were removed after the process exited. The retained input is `hub-archive-slice.py`.

This verifies the Windows archive slice only. The actual Hub backup, restore, readiness, checkpoint and edit continuation have not completed. The code changed while the original live graph capture was active; that run may recapture sources and must be observed separately.
