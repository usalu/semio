# Native Codebase View

Both native dashboards have a Codebase tab for Projects, Builds, Tickets, Goals, and Blockers. The tab uses the existing API authentication and a 35-second Codebase request timeout. Filters, search, sorting, and detail rendering run locally on the decoded response. Historical mode points back to the live view for Codebase data.

Build details cover runs, workers, fleet cache, measured critical paths, untimed structural paths, and phase timings. Nested or parallel phases are labeled separately from elapsed and other time. Artifact details distinguish local receipts from shared install manifests and label the publisher for shared observations. Build health supports search by unit, worker, or family, with separate blocked and broken worker lists. The iOS result list renders lazily and Android limits the initial result page to 75 rows.

The dependency graph supports package search, status filtering and ETA order. Selecting a package opens its directed neighborhood, with navigable dependency and dependent links and the reported critical rebuild path. The estimate inspector distinguishes rebuild duration from the absolute finish time, shows historical timing and missing timing data, and leaves absent package details unavailable. The synthetic fixture exercises forward and reverse links and nullable timing data.

The iOS simulator app built for both architectures in `native-codebase`, and the standalone Swift contract passed against the shared synthetic fixture. The same fixture is used by the Android JVM contract. Android build and JVM execution remain unverified on this host because it lacks a configured JDK and Android SDK. No live app was launched by this component check.
