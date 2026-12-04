# Stdio registration source drift

The live native registration owner, PID 16901, still compiles source snapshot sha256:59085c63d2a5. It recorded 23 tracked inputs at launch. A new hash check found one live difference, 🌎️hub/Cargo.lock. The held workspace lock also differs from the original recorded digest. Cargo produced 321 artifact records, with no named registration verdict or held witness at the latest observation. The source verifier still requires the live and held inputs to agree before reporting a pass.

The held and live lockfiles both list 4,891 packages. Nine dependency records differ, including Hub crates changing from the umbrella value crate to narrow value owners. The held and live file timestamps differ. That identifies the drift and its contents, while the logs do not establish which process wrote either lockfile.

PID 14029 waits for the current Stdio owner to retire, for the normal memory and physical storage gates, and for its exact terminal receipt. If the older native command finishes with all three laws passing but the live tracked inputs changed, the retry requires one captured snapshot, the matching root terminal marker, an explicitly stale live-source field, and no contradictory witness or other active Stdio scheduler owner. An independent SQLite oracle reproduced refusal before the recovery change. The full verifier passed afterward. The existing failure branches remain available for the typed storage or SIGKILL cases.

The actual programming workflow still benefits from capturing the expected source and lock digests before preparation and verifying them again before compilation. A consistent locked workflow should make any dependency-resolution rewrite a separate explicit input with its own owner and receipt.
