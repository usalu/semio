# Native Windows and Linux Fleet Acceptance

The public test-file request selected the repository process termination Rust crate via `🧰️framework/🔨️modules/🏃️process/🪓️termination/🦀️.rs`. It asked the normal authenticated checkout ingress to run on Windows `g1-m05` and Linux `g1-m04`.

The installed CLI and MCP both refused named placement with a typed `launcher-bound fleet reader unavailable` result. The 4068 diagnostic executable, SHA-256 `86cc0c7f684b596baeecf8b2651de5882a5447340859077d29f88464414fed15`, reached the native placement reader when invoked with the real workspace. With explicit platform, both named test-file requests and a separate lightweight doctor operation ended with `no ready checkout candidate`. Without explicit platform the same authoritative route returned `scheduler has no registration` independently for both machines.

The supported MCP platform-only fallback additionally attempted placement. Windows returned `no ready checkout candidate for win32-x64`. Linux reported HTTP 503 for content object `ffe126827b0ff2dd048cc4470aa9401b49bee4b47dce5e19e06318bca92ceac7` before an observed execution start.

The worker inventory separately identified `g1-m05` as working in workspace preparation with a stale, lagging tree, and `g1-m04` as ready with a stale tree. The named checkout selector requires exact ready liveness from its physical reader, and scheduler placement independently requires an enrolled worker. The two real remote test submissions produced no worker terminal result, no test counts, and no usable acceptance receipt.

The preserved ingress results are in `🗑️generated/routes/fleet-native-acceptance-named-mcp.json`, `fleet-native-acceptance-platform-mcp.json`, `fleet-native-acceptance-eligibility-mcp.json`, and `fleet-{windows,linux}-4068-{native-test-file,native-doctor,scheduler-platform}.log`. The Ubuntu GNU ARM64 guest has separate native compiler and installation authority.

A later platform-only Linux retry after the host recovered about 32 GiB free again returned HTTP 503, this time for a different content object `ad4614f8e983a7f77d9208af9084f1423a53fdfc43a23950a107274ff2ece996`. The current Windows worker was still in workspace preparation and its replica report now described a stale diverged tree. The later typed receipts are retained in `🗑️generated/routes/fleet-native-acceptance-after-cas-relief.json`.
