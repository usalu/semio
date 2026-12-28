# Table reveal source peer audit

Read-only authenticated fleet mesh calls with `SEMIO_REPO_SEAL=sealed` found divergent peers. `g1-m20` reports live engine importer SHA-256 `15fd50b8f48659f35a4786b1fdcc385b35d8b7784af94eff20122c8aa8af1e75`, child `table-reveal.rs` SHA-256 `48f27c5c5ccb867e6ab1a0e36b58f3de007812cbfe58056bedc5b9ae2d07e5c2` (6,855 bytes), and `table-reveal.json` SHA-256 `861e7c2dff8be694c3567bb507993b2969f9bc046c8ab3200f0f825728623c93` (1,922 bytes). Its child has `include_str!("table-reveal.json")` inside a test-only module.

`g1-m10` and `g1-m03` both report engine importer SHA-256 `6bf7d9e69892b35a257bbb4bcc67e5e5dd0061dbf5dcaac4fde8b47798475bed` (4,279 bytes), and neither provides the child or fixture in its worktree. They cannot corroborate the matching importer or child. Two matching authenticated peers were not established; no file was written or overwritten. If a second peer with the exact importer and byte-identical child is later found, recheck local importer and child at time of action and independently verify the test-only JSON before copying any file.

Read receipts: `20261227T054918895Z-91593-elxycv` (m20), `20261227T054935623Z-92236-mn5db3` (m10), `20261227T054957355Z-93028-ea99df` (m03). No compiler or active-cut mutation was run.
