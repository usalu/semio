# Held Serve Contingency

The direct managed React serve writes a closed instance lease with owner, variant, profile, PID, port, origin and serving state. Its own output names the instance directory, owner and origin, and the instance holds a private activation receipt. The serving transition is driven by TCP readiness. The current lease and output do not provide an authenticated connection between the lease PID and the runner's command process when agent pools schedule execution.

The serve's requested Hub is passed through `S_HUB_URL`, but the session logic can continue with no Hub if its readiness request fails. Neither the instance lease nor the nonce-protected CAD activation receipt names the selected Hub. The normal two-peer reports can establish the Hub behavior after a browser journey, but cannot provide the requested pre-readiness binding. Starting a held server while assuming a chosen port and environment prove those identities would weaken the requested check.

No runner change or live process action was made. A safe implementation needs an existing authoritative owner-to-command and Hub-binding witness, or an explicitly designed first-party receipt for both before the browser work. The retained Hub's immutable publication checks remain unchanged.
