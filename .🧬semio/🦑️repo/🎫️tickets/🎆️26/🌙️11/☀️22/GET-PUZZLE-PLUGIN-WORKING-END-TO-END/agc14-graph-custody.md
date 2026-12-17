# Graph custody store refused the publication: Invalid

## Cause (two stacked, both proven)

1. The installed `repo` (all three binaries under ~/.local/share/semio/repo/g and ~/.local/bin/repo, built Dec 7/8) embeds the storage ledger schema of that day: `capacityBytes` maximum 103080263680 and `maximumBytes` maximum 274877906944 (proof: schema text extracted from the binaries). The cache images on disk were grown later (rust image.json of Dec 11 13:54: `maximumPhysicalBytes` 171798691840, graph 10737418240, dependencies 38654705664, products 33285996544). The checkout schema was raised on Dec 11 13:57 (1 TiB bounds). `RepositoryBudget::for_existing_images` (cache/budget crate) therefore rejects the rust image in the old binary, skips the partition, and fails its final `rust.capacity_bytes != capacities["rust"]` check with `BudgetError::Invalid`. `read_repository_charge` (custody/budget.rs) mapped that to the bare `GraphReservationError::Invalid`, which every reader prints as `store-Invalid` and the fresh producer prints as `Invalid`. This is why even the fresh seal fails: its publication opens the same ledger. The progress lines `r/image.json ... l/image.json` are the eight partition receipts being read right before that check.
2. The stale binary cannot heal itself: the launcher's self reinstall (`repo run repo-mcp:install`) died with "Unowned Cargo compiler configuration flag", because `.cargo/config.toml` (target.wasm32-unknown-unknown, hashed symbol names) uses `-C symbol-mangling-version=hashed`, which the closed flag allowlist `admission/🧬️schema/🔣️.json` (`codegen`) did not own. Every `repo cargo` call hit the same refusal.

Not the cause: disk/inodes (48 GB free, 86 % inodes), store corruption, stale lock, the unmounted fleet store (only skipped), schema mismatch of the generation documents.

## Fix

- admission schema: `symbol-mangling-version=hashed` owned; corpus cases added (accepted wasm config with hashed names, rejected `legacy`).
- `GraphReservationError::Ledger` (new): the ledger refusal of published image sizes is named instead of `Invalid`; mapped in budget.rs, pinned_snapshot.rs (`pinned-store-ledger`).
- en/de reason texts `store-Ledger` and `store-Invalid` in the generation message catalogue (schema + regenerated runtime subset); `repo graph --graph-policy=fresh` now prints the localized reason (native_graph.rs `refused`).
- Tests: budget fixture `published-images.json` (grown images admitted, oversized refused), script-runtime fixture `graph-custody-refusals.json`, admission corpus.

## Evidence after the fix

- `repo run repo-mcp:install` now exits 0 (generation 75f8bf86... in ~/.local/share/semio/repo/g, log `🗑️generated/agc14-install2.log`); the first attempt of it died on the unowned flag, a later one was only my own `timeout`.
- `repo graph --graph-policy=fresh` exits 0: `generation=0 projects=5492 targets=19060 edges=99738` (`🗑️generated/agc14-graph-fresh.log`). Caveat: this run completed with the previous binary and no custody refusal was printed, so the ledger refusal was observed through the read path (`repo show projects`: store-Invalid) and the schema extraction, not reproduced again after the fix.
- `repo show project semio-hub-puzzle-component` exits 0 and lists targets build, check, test, component (`🗑️generated/agc14-show-project.log`).
- Not run: the new Rust tests (budget `grown_published_images_are_admitted_and_oversized_ones_are_not`, script-runtime `custody_refusals_name_their_reason_in_both_languages`); the bun admission corpus test passes (2 pass).

## Rust test run (coordinator request)

`repo cargo test -p semio-framework-repo-cache-budget --lib grown_published_images` was tried twice through the wrapper. Each time the stale-binary ingress reinstalled repo successfully (8 min, then 2 min) and then refused to start natively: "The capacity policy of the checkout is unreadable or no longer fits this repo binary ... [stale-binary-contract]". The freshly installed binary does not match the checkout's capacity ledger contract (x-contract) and the next call reinstalls again, so no Rust test could start. The cause is outside the graph custody change (the capacity schemas under host-capacity were last modified Dec 7/yesterday, not by this work); it needs its own look. Both new tests are therefore still unrun; the script-runtime test was not attempted for the same reason.

## Reinstall loop (root cause and fix)

Cause: the loop was not a contract mismatch of the installed binary. The MCP server (pid 36732, started 05:06) and its `repo cargo` children run the Dec 8 generation `dc5d12c9...`. A reinstall never writes in place; it publishes a new generation (75f8bf86..., current.json). `reinstall::binary()` re-executed `current_exe()`, i.e. the old, still existing generation, which then correctly refused (`policy_admitted`: its compiled x-contract differs) and asked for a reinstall again. The CLI `repo` on PATH follows current.json and works (`repo cargo ... locate-project` exit 0 with the 07:02 build; the embedded policy equals the checkout policy byte for byte).
Fix: `choose()`/`binary()` in `admission/🔁️reinstall/🦀️.rs` re-executes (and installs with) the launcher found on PATH, falling back to the running binary, then plain `repo`. Test `the_launcher_on_the_path_wins_over_the_running_generation`.
Remaining: the running MCP server keeps its old binary until it restarts, so MCP cargo calls stay stale until then; use the CLI (`repo cargo`) meanwhile.

## Test results (CLI wrapper, one at a time)

- budget `grown_published_images_are_admitted_and_oversized_ones_are_not`: ok (agc14-test-budget.log)
- repo-cli `custody_refusals_name_their_reason_in_both_languages`: ok
- repo-cli `the_launcher_on_the_path_wins_over_the_running_generation`: ok
