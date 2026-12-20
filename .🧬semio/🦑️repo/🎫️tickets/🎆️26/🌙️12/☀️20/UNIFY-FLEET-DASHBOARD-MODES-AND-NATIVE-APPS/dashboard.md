# Fleet Dashboard Delivery

The [operating guide](../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/README.md) describes the web, TUI and CLI modes, worker configuration, HTTPS, user roles, CI commands and native app targets. The dashboard crate owns one kernel, a local event journal and worker command execution. The web page is embedded in the binary. Both native apps consume the same state and action contract over HTTPS.

## Verification

- The Rust repo executable and the dashboard executable both linked. All 19 dashboard library tests passed. The binary and documentation test targets also completed. The CLI entrypoint routing vectors passed.
- A live test ran two isolated worker instances through the compiled dashboard executable and simulated an unreachable third node. The integration script compared command cases and real state to Ajv, checked viewer boundaries, read both current and dated inventory through the API and CLI, launched an inert prompt client, terminated a disposable process, verified the cache command with an isolated substitute, served an HTTP page on a worker and fetched it from a separate client before stopping the service. No real user processes, billed AI sessions or shared caches were used for this test.
- A separate TLS test generated an ephemeral certificate and verified a trusted request and rejection of an unencrypted network bind. Real hardware verification used one Mac and loopback networking. A physical phone on the LAN, actual remote fleet accounts and installed agent CLIs were not exercised.
- [Browser verification](console-browser.md) covers Chrome against a deterministic contract and a live read-only smoke test. [Terminal verification](terminal-verification.md) covers enhanced and plain PTY sessions. [Host telemetry](host-telemetry.md) covers platform-specific providers and measurement limits. [Native verification](native-dashboard.md) covers Swift, Kotlin, APK signing and toolchain limitations.

## Operational choices

- The worker journal stores prompt text and inventory locally, with 90 days of retention by default. The API returns a moving 24-hour window ending at the chosen time and at most 2,000 events. The most recent hour retains individual samples. Older chart points are per-minute averages. Historical process inventories are reconstructed from hourly checkpoints and changes. Program inventory refreshes every five minutes. Earlier machine history requires previously recorded observations.
- Power is battery discharge where supported. On external power or hardware without a provider, the UI shows an unavailable reading. Repo blockers are limited to the top 20 entries per observation. Process control rechecks the name of an observed PID before sending a termination request.
- Cross-device access requires a trusted HTTPS endpoint, per-worker configuration and credentials. Explicit project entries supply a reachable URL and fixed launch arguments for pages served on the network. The dashboard does not publish private loopback services to the internet. Cache cleanup runs the repo collector for NX tooling and temporary cache areas.
- The [integration audit](console-audit.md) preceded the changes to bounded peer reads, recent history caching, hourly deltas, expiry, TLS and request identity in Swift. The [mobile audit](mobile-audit.md) preceded the Gradle provisioning work.

## Shared build repairs

The managed runner initially queued on memory capacity, then used a previously sealed graph without the new mobile project. Verification used the authorized native fallback. The full repo build exposed a duplicate capacity receipt method, a compiler error file reader restricted to test builds, and calls through a former graph routing module. The duplicate was removed, the existing reader was made available to its production caller and the launcher now calls the owning graph module. The CLI compiler diagnostic regression, both native graph output regressions and the exact child environment receipt regression passed. The mobile build script, Gradle provisioning module and archive installer passed focused TypeScript checks.

## Remaining verification limits

The default macOS toolchain on this machine contains Command Line Tools only. The iOS app project needs Xcode with the iOS SDK for an app bundle and simulator run. Linux and Windows host and terminal code received cross-target checks. Live execution on those platforms and mobile device interaction remain unverified. Temporary toolchains, artifacts, journals and test credentials are excluded from the delivered sources.
