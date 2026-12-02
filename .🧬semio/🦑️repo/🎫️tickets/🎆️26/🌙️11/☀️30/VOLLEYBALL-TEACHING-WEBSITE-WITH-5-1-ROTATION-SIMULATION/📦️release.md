# Release Staging

`repo run @teaching/volleyball-site:stage-release:release` reads the verified release Vite artifact under custody and stages public files to `🌐️site/📦️packages/🟦️typescript/dist/release/site`. The target validates the host, entry, manifest, and document references before preparing a replacement. Artifact metadata is excluded. It leaves the prior staging directory intact on prevalidation or copy failure and attempts rollback if installation fails. The actual host and DNS require separate configuration.

The language-independent feature scenarios accompany Vitest tests using jsdom to parse the exported document.

Native Node checks passed for export, jsdom canonical parsing, encoded icon references, metadata exclusion, invalid host, missing entry and asset, and cancellation preserving the prior export. The compiled release also passed the artifact validator. The repository test wrapper was blocked by a shared test-file lease.
