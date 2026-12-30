# Fleet recheck 2026-12-28 08:02 UTC

`repo fleet status --json --section=hosts` reports g1-m21 free, executor idle with headroom and 76,559,659,008 bytes free. However `repo fleet why-not-ready g1-m21` reports `refused by the launcher check (stage-held)`. g1-m22 reports refusing headroom with one running job. No current-source eligible remote route is established.

The supported narrow browser release entry remains `repo components describe nest --profile release --facet browser --snapshot-sources`. Previous receipt cut `56bdf373d8dc8e07ac4b0843bba1726ed524b2e3b9e020cef99c0cf8a533def4` is not independently matched against an exact current Nest source hash in this recheck and therefore cannot be treated as current. No release or competing native build was started.
