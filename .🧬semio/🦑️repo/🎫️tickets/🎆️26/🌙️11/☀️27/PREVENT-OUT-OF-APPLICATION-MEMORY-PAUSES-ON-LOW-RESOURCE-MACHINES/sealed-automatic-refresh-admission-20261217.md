# Sealed automatic refresh admission

The outer sealed trampoline could start a detached promotion before a capacity-run command obtained its grant. During Layout boot this added an unadmitted promotion to the active build trees, after which the inner candidate joined it while holding a 2 GiB reservation.

Automatic refresh now starts only for read-only status commands while a fresh warden is calm and not holding, no managed work is queued or active, and only measured small interactive-service residents are present. It checks again under a nonwaiting physical single-flight lock, declines an existing promotion leader or claimant, and binds the spawned wrapper to the published claim. A failed claim publication cancels its own wrapper. The wrapper rechecks idleness and asks the native capacity owner for an independent speculative grant before starting promotion. The promotion mode itself holds the declared capture reservation through staging and publication; a valid sufficient inherited grant is reused rather than booked twice.

A capacity run with an existing sealed door avoids optional door/kernel drift scans and coherence retries before its own admission, while explicit promotion, current-tree requests, restarts and missing door snapshots retain their existing paths. A coherent previous partition group remains the fallback. Routine deferral is silent.

Local verification: eight focused Bun tests across refresh gating, physical lock contention, native custody and inherited reservation passed with 144 assertions; the separate existing single-flight tests passed, and the closed policy test passed. A read-only live status check returned non-idle during active work. No new promotion or production refresh was launched, so this source change has not been validated by a live promotion and existing running snapshots do not automatically contain it.


## Source-audited activation route

After Layout acceptance, a direct current root-script capacity command can admit the actual current door before promotion. From the checkout, keeping the already verified isolated launcher environment:

```sh
SEMIO_MACHINE_STATE_DIRECTORY=/Users/ueli/Documents/semio/.cache/d repo ./📜️script.ts repo capacity run --memory=2048 --class=batch -- env SEMIO_REPO_SEAL=promote repo './🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/📜️script.ts' repo capacity status
```

The outer root script sends capacity directly to the current capacity command rather than entering the historical sealed front door. The retained grant travels to the child, and the explicit current door validates and reuses it before capture. The grant also forces the stage fan-out to one. Bare SEMIO_REPO_SEAL=promote on an installed repo is sufficient only if the current door/trampoline source actually loads; the known historical fallback prevents that assumption. This command was audited from source and was not executed.
