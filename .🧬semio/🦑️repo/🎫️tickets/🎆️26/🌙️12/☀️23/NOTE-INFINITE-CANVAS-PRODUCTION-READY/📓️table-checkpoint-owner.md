# Table checkpoint owner isolation

Table session checkpoints now use the active LocalDocumentOwner recoveryDocumentId as the storage document key, with plugin, app, canvas, block and cell in the target. An absent, unresolved or retired owner neither writes nor recovers a checkpoint; normal editing remains available. Recovery subscribes to owner identity/retirement. An open editor remounts when its recovery document changes, and an old callback cannot commit into the new owner. Same-document remount still recovers an unchanged-base cell.

Red run 20261228T055102766Z-75135-5blwow reproduced both cross-document recovery for identical canvas/block IDs and checkpoint creation without an owner. Green run 20261228T055303815Z-91905-lzn7dg passed three owner-isolation/remount/switch tests. Existing editing suite passed six tests in 20261228T055324860Z-94921-zen8q6. Neutral no-owner fixture was checked by AJV and SQLite in 20261228T055233159Z-87342-b2tjyw. Repo limits found no files near limits.

This remains the existing sessionStorage same-base recovery mechanism; it is not a durable command receipt, a crash-safe outbox or cross-tab fence. Historical scene-id-only keys are intentionally not read. No browser release or heavy build ran.
