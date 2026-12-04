# Firefox Preview Activation Identity

The extension route returns HTTP 503 when the installed extension does not match a committed activation identity. The Process publication helper recorded the SHA-256 of the component receipt file, while the production guard accepts the complete component digest. The observed installed files matched their published counterparts, but the committed-extension verification rejected the receipt hash. This is an activation identity mismatch, not evidence of bootstrap warming or Vite option drift.

The helper now records `activationComponentDigestV1` for both published components. The focused Bun regression checks both identities against the production component digest and confirms they differ from the receipt-file SHA. It passed one test with four assertions. Reactivate the published pair using the corrected helper, then rerun the served verification and Firefox acceptance.
