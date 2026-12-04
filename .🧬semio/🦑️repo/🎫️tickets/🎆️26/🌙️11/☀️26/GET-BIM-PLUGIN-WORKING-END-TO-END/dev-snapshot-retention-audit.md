# Dev Server Snapshot Retention Audit

The previous React server was started from a manually selected captured checkout, and that checkout was later pruned. That observation does not establish that the standard issued dev path loses a live snapshot lease.

The repository command snapshot is a leased lane, distinct from a checkout-snapshot holder. In `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts`, `snapshotRunV1` takes the lane lease before capture, spawns the root-mode child, awaits its close, and releases the lease in the enclosing finally block. The dev serve owner awaits `runViteBunxDev`, whose `serveViteCommandV1` awaits the owned Vite child. The parent lane owner therefore remains alive and holds the lease while that standard child server runs. The existing `📸️snapshot/🧪️tests/🔒️lane-in-use/🟦️.ts` checks that concurrent commands keep their own held trees through child exit.

The special issued `s` playground cut uses a separate checkout-snapshot store. `captureCheckoutSnapshotV1` registers the capturing process before publishing the root, and the source-cut and overlay callbacks await the owned child and Vite operation. Its live holder differs from the lane lease and the APIs must not be interchanged.

No narrow missing transfer was established for an issued standard dev command. A manually selected snapshot path has no demonstrated holder, and adding a checkout-snapshot holder to the lane path would protect the wrong store. No server, running process, or runtime source was changed. This is a static ownership audit; it did not reproduce a prune against a running issued server.
