READY: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H232/stage-gate-needs (plain live, no after, 7 files: 3 live bases (0 stale vs live 08:00), 4 new; land typecheck passed 08:24 on the COORDINATOR, one process, 214 s, budget table restored identical; touched tests: overlay-policy 3/0, test-file main test 28/0, both on a proof copy; does NOT touch land/gates, so H205 needs no rebase for it)
READY: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H232/s2 (= H203/s2 + s2c folded, 38 files, after stage-gate-needs, land with --rebase; 0 stale vs live 08:30; land typecheck passed 08:30 on the COORDINATOR as cumulative stage-gate-needs+s2, 120 s, one process, budget table restored identical; main execution test 3/0 in 6.9 s on a proof copy; the two real-workspace tests were NOT run (they report not verified in an overlay by design); needs test 8/2 with 2 proof-copy artifacts, see below)

# Result H232 (repair partner 2 + gate stage)

## Cause
`repo test-file` (the one command the land tests gate runs on the coordinator AND on a worker, root = the overlay) read its policy through `import policy from "../🔣️.json"`: the LIVE needs table, whatever checkout it judges. A staged test file with its staged needs row ran for real in the overlay.

## Change (SP/H232/stage-gate-needs, all in build/🔬️test-file)
- `readCheckoutTestFilePolicyV1(root)`: policy + schema of the checkout when it holds them, else the tool's; invalid -> typed bilingual refusal `policy.invalid` (exit 2). `TEST_FILE_TOOL_FILES_V1` names the two files. The command uses it for routing, tables, Vitest owners and the run (ports.run.policy still wins).
- An unmet need already yields skipped+unverified ("not verified") in the gate; a staged need kind live code does not know is unmet too. No change to land/gates.
- Tests (new dir 🧪️tests/🗂️overlay-policy: fixture + independent Python oracle + TS): 8 cases TS vs oracle; tool files exist in the checkout; CLI end to end with a stub needs port (staged file with unmet staged need: skipped+unverified, body never ran, exit 0; broken policy exit 2; texts en/de).
- Proof (coordinator, one process): overlay-policy 3/0; mutation control (command reverted to bundled policy) 2 fail; test-file main test 28/0 (127 s).

## SP/H232/s2 (replaces H203/s2 and H223/s2c)
- H203/s2 tree overlaid with s2c's tree (execution main test without the two real-workspace tests; inventory + graph-owners as own files with declared-source-roots / real-graph-headroom needs; needs rows, suites table, needs test). `after`: stage-gate-needs. Bases 0 stale vs live. New files listed with null bases; the stale base entries of the removed H223 files are gone.
- Proof: main execution test 3 pass in 6.9 s (proof copy). Needs test 8/2 on the proof copy: both failures are proof artifacts (it reads the LIVE checkout, which lacks the inventory file and the fixture's sourceRoots until s2 lands; the overlay holds them).
- Landing order: stage-gate-needs, then s2 (--rebase), s3, s4, H205. SP/H223/s2c and SP/H232/s2c are obsolete (the folded s2 contains them).
