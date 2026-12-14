# PDF Codec Lock Scope: WH

The managed `repo stage lock` request timed out after 300 seconds. Run `20261212T055631038Z-32605-hvyv6n` recorded the offline outer `✏️s/Cargo.toml` update as exit 130; the repository ledger reported no remaining stage-lock holders, waiters or grants. No lockfile had been staged by that run.

WH now contains a **manually constructed provisional PDF workspace lock only**, based on unchanged live SHA-256 `877a506cabf789c8785181505356877cd93886fd868d29afaa9d28ed406c7758`; staged SHA-256 `da7cd56d6aea382336162d7fc37896100364e50652c1f1c1bf3bda21f48a0415`. It adds the two new 0.1.0 workspace package entries with exactly the five direct dependencies declared by each owner and adds both edges to the PDF root package. Each referenced package is unique in the preimage. Other package entries are unchanged. Stage base hashes for all existing files still match live and new files are absent from live.

A conservative reachability walk over all name-unioned edges in the staged lock found no path from either owner, or the PDF root, back to itself. This checks recorded lock edges, not Cargo's full current manifest/feature resolution. The generated owner manifests and path dependencies still require Cargo offline resolution, and `repo stage lock` must normalize the complete workspace closure before landing.

The following 21 existing lockfiles under `✏️s` currently contain the PDF root package; they are evidence of possible downstream lock scopes, not proof that every current manifest reaches it. None except the PDF workspace lock was edited:

- `✏️s/🔌️plugins/✒️writer/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.lock`
- `✏️s/🔌️plugins/🎞️animate/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation/Cargo.lock`
- `✏️s/🔌️plugins/🎥️shooting/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.lock`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock`
- `✏️s/🔌️plugins/📏️layout/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.lock`
- `✏️s/🔌️plugins/🔱️trinity/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/Cargo.lock`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/Cargo.lock`
- `✏️s/🔌️plugins/🗒️note/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/Cargo.lock`
- `✏️s/🔌️plugins/🧩️puzzle/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/Cargo.lock`
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/Cargo.lock`
- `✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock`

The failed managed run also identified the outer `✏️s` workspace as an affected resolution scope even though its current lock does not contain the PDF root. Further stale or newly introduced path-dependent scopes must be determined by the repository closure resolver. No BIM-scoped WI/WG files were changed, and the version-owned registry inventory remains staged.
