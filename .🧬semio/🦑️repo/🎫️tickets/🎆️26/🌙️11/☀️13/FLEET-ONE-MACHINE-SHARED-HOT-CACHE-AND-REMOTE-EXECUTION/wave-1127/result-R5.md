# R5 repair (H413c, H419q, H486)
- H486: stage tree has no stage.json (never checked out, hence rc=2 "No staged changeset"); all 7 files are byte-identical to live (already live) -> nothing to land, no queue entry.
- H413c/H419q: only failing gate is build suite-law: live file 🗂️queries/🧪️tests/🟦️.ts (peer, git-staged 12/02 23:22) is unrouted in build/🗂️suites/🔣️.json; the test fails on the live tree too (baseline verdict was stale). Not stage-caused.
- Fix: restage R5/H413d adds that file to suite build-native-tool-route (files list); R5/H419r = H419q unchanged, queued after H413d.
- check: build suites test 12 pass with fix; caching/process suite-law reds are live-baselined. H419r not separately checked.
