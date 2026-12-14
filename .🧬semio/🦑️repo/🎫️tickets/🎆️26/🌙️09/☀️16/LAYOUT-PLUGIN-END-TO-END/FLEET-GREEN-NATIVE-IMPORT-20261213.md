# Fleet Green Native Import

The sole `publishBuiltArtifactsV1` consumer is the green-release adoption owner. No implementation of that export was found in the scoped lost-file records. The current built-artifacts owner also predates the `publication` argument now supplied by the release build, so Fleet publication itself remains inconsistent.

The green owner now loads that provider only when it has selected a restorable green generation. If the provider is missing, adoption fails explicitly before touching the destination. Ordinary local native builds can import the green contract-recording owner without resolving this Fleet-only export. This does not claim successful Fleet publication.

The existing green tests could not execute: `repo test-file` rejected the checkout policy because `/pool` is not allowed. An attempted lightweight `repo exec` load did not return promptly and was cancelled. No Cargo build or daemon change was performed.
