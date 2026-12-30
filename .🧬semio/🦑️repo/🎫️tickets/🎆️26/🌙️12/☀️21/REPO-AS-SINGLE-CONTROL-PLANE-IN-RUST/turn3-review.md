# 🔎️ Independent review of turn 3 as in the live tree (22 December, read only, nothing run)

`B` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`, `R` = `…/⌨️cli/🧭️repo-cli/🏃️script-runtime`.

**Holds:** native production writes only below `.cache/b/g/native` (`R/native_graph.rs` → `seal_native` → `native-producer/🦀️.rs:227`); no production path calls `publish`. The one native writer of the shared store is `graph reset`. `fresh_route` admits `graph`, `show`, `inputs` only; `run --graph-policy=fresh --dry-run --exclude-dependencies` plans from native inference and prints, it executes nothing. No fault found in `bookedBy: "route"` or the hold time.

## Faults

1. **Sealing again cannot help any more.** `B/🗂️queries/🦀️.rs:172-184`: on `stale-for-output` the query calls `with_seal`, which now seals into `.cache/b/g/native`, then re-reads the shared head, which nothing changed. A whole production is spent and the refusal stays. The same holds for every text that tells the user to run `repo graph --graph-policy=fresh` to repair the shared generation (`B/🕸️graph/🕰️generations/🧬️schema/🔣️.json` lines 97, 128, 129, 133, 141, 144, 167-175 and the German twins): that command now takes the native route and leaves the shared head as it was.
2. **Two native runs at once can lose documents.** `B/🕸️graph/🏭️native-producer/seal.rs:288-305` takes no lock, and ends with `retire(…, grace 0, …)` (`:305`, `:234-260`), which deletes every fragment, index and assembly that the newest four manifests on disk do not name. A second run has written its documents (`:295-299`) before its manifest (`:302`), and skips existing ones (`:298`): the first run's sweep removes them in between, and the second then points at a manifest with missing documents.
3. **Refusal without any text.** `R/native_graph.rs:34-35`: no reserved CPU gives exit 1 and prints nothing.
4. **English-only refusals.** `R/native_graph.rs:52` and `:59` print the raw `io::Error`; `B/🕸️graph/🦀️rust/native_graph_output.rs:57` does the same for output errors.
5. **Outdated generation served without a word.** `B/🗂️queries/🦀️.rs` (`NoLocalGeneration` arm) answers `show projects|targets` from `catalogue_names` (`native-producer/🦀️.rs:346-351`), which takes the private manifest whatever its age, identity or implementation; `unsealed` is false, so no notice is printed.

## 🔁️ Second look: turn 3b (live tree, read only, nothing run)

The five faults are repaired where they were reported: the lease in `seal` covers write, pointer and retirement; the report that needs a current generation (`Project{report}`, whole report) reads the private store, so the reseal can clear it; the refusals speak en/de. `TaskInputs` and `Frames` accept a stale generation, so no reseal is wasted there.

Left, by reading (`B`, `R` as above; `N` = `B/🕸️graph/🏭️native-producer`, `D` = `B/🕸️graph/🕰️generations/📖️documents`):

1. **A failed identity capture still seals.** `R/native_graph.rs:58-65` turns every other `producer_identity` error into `None`; `N/🦀️.rs:316` then stamps `sha256("semio-native-graph-producer-v1")`, which no reader admits. The command ends 0 with `generation=…` and every query stays stale or unsealed.
2. **Stale hint that cannot work on an oversized closure.** `D/public_catalogue.rs` (`admitted`) keeps `implementation-oversized` only for `stale-for-output`. Catalogue and stdout answers are served as `stale` and advise `repo graph --graph-policy fresh`, which refuses with `implementation-oversized`; the answer never says why it is stale.
3. **Reset waits silently.** `N/seal.rs:283` `held.lock()` blocks with no notice and no cancellation, unlike `lease`.
4. **Private store present, not admitted, no shared one.** `D/public_catalogue.rs:383` skips the absence check once a private pointer file exists (a tombstone or a foreign identity counts); `:405-411` then reads the absent shared store, so a project question gets a store refusal instead of `projectNeverSealed`. The error code that comes out was not traced.
5. **One exit is not a named outcome.** `R/native_graph.rs:36` returns a literal `1` for the capacity refusal.
