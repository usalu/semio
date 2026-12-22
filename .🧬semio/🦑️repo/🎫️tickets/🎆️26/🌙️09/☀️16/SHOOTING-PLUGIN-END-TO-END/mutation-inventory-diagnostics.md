# Shooting Mutation Inventory Diagnostics

The managed prototype inventory invoked document, config, and presence, and all three returned bridge status 2. The inventory orchestration selected only the final bridge error line and obscured preceding ingress diagnostics. Its bounded failure report now retains the original stderr prefix; the bridge also delivers captured stdout on failure, since ingress refusals may write there. Both remain bounded by the existing capture and report limits.

A subsequent diagnostic run uses the actual user launcher, prototype mode, one Cargo job, and local-only offload settings. Its result is recorded in the ticket generated log while it runs. Two initial invocations using the distinct repo tool binary rejected the script argument before launching Cargo.

The managed diagnostic retry exited 1. Its newly visible upstream message states that the installed repo is older than the checkout Cargo contract. All three native calls refused before executing Cargo. A further single managed retry binds the already verified prototype repo executable via the supported SEMIO_REPO_BINARY environment while retaining the ordinary user launcher and single Cargo job.

The prototype-bound retry also exited 1 without a Cargo build: the prototype executable handed off to the currently active installation generation, which refused the same stale Cargo contract. The normal route requires the installed generation to settle before it can establish mutation inventory.

The prepared direct-native diagnostic is `mutation-inventory-native.mjs`. It builds the exact standalone bridge manifest with the pinned nightly, locked/offline dependencies, one job, isolated ticket target/build directories, and the ticket native registry. It runs each of the three coordinate requests and compares the real descriptor output to its own authored manifest using independently parsed JSON, including exact IDs, variants, outcome sets and coordinates. Its output explicitly records that no managed receipt was created. Syntax check passed; no build was started while managed jobs are active.

The managed-capacity direct native fallback compiled the real standalone bridge with pinned nightly, locked/offline dependencies and one job. It exited 0 after independently matching all descriptor IDs, variants, outcome sets and coordinates against the authored manifests: document 34, config 6, presence 1. This is diagnostic native execution, not a managed inventory receipt. Its recorded output is in the ticket generated log.
