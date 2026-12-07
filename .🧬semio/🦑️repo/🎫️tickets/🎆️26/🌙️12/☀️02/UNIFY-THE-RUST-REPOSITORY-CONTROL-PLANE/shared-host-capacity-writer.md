# Shared host capacity writer

The default host has one live host capacity store at `~/Library/Caches/semio/host-capacity`. Its retained frontdoor already writes a shared `grants` and `queue` roster and takes a directory ownership token under `lock/owner`. The previous Rust capacity implementation required the presence of exclusive files `ledger.lock` and `ledger.version`. The retained writer refuses either file. Installing those files into the default store would split the gate and interrupt retained work. Initializer use was limited to Rust tests and isolated qualification.

The shared ledger schema now declares the writer directory, owner file and grace for incomplete owner publication. Rust takes the same single exclusive writer directory as TypeScript. A Rust claim includes the complete owner token at publication. TypeScript parses and respects that token and no longer evicts a verified live writer simply because time elapsed. A dead, observed owner can be cleaned under the same kernel lock on its owner file. An incomplete owner directory can be removed only when it is old and physically empty. An ending writer releases only its own token. The same layout supports cold atomic initialization and opening the existing host store in place. The code refuses the former exclusive layout instead of initiating an in-place conversion or opening a second ledger.

Both publishers use the same grant, waiter and format wire. A retained current-format grant can be counted without injecting a Rust revision or claiming mutation rights. Native borrowing and mutation still require a versioned grant and existing custody proof. When a live grant has an upgrade request, the roster preserves both rows but the reservation is counted through the live grant. If a rich retained operation needs its full current publisher, the native waiter temporarily leaves the queue and reports the recorded wait. It can requeue with its original arrival afterward. Existing owners never get retired or rewritten to unblock a native tool request. A concurrent row publication yields a retry instead of a partial roster or spurious failure.

The test fixtures share ownership vectors across Rust and TypeScript. They also cover cancellation before roster use, same-ID active grant and queued upgrade, unrelated retirement refusal, and a live test exchanging the writer token between separate Rust and Bun processes. No shared host writer state was changed during implementation.

The native ledger suite passed all 23 cases. The native selection suite also passed the added active-grant cancellation law. Nine Bun acquisition and physical interoperability tests passed, with the retained gate suite passing 35 cases and skipping one platform-specific case.

The existing paid-graph test exposed a second accounting mismatch. The test requested a 3,072 MB target minimum and a 2,048 MB physical paid floor. The selection guard used the larger value while plan validation accepted the smaller physical floor. Both now use the same schema-authorized minimum. The existing queue-arrival test also now supplies a recent timestamp relative to the test clock.

The public coexistence acceptance ran focused artifact `103bc6156ae34802b6492c0edc8b014927e059c226c90b64ad9bef9be57759e3` against held 3295 using the same real gate directory for both publishers. Bun acquired a 128 MB fixed grant using the actual host sample. While it held that grant, the Rust command acquired a scoped booking, observed the pinned Rustup toolchain, and returned exit 0. Both rows were physically present during the overlap. The original owner, admission timestamp and reservation remained stable. The native grant retired first, and the fixture had no grant or waiter left when Bun released its grant. The full scenario took 200 ms. The candidate performed no source capture. Its native run history was written under generated ticket output, and the checkout history roster stayed unchanged.

The read-only Rust recognition probe accepted the actual default live store without taking the lock or creating a ledger marker. The German public invocation on the actual default store reached its native capacity queue, emitted localized wait progress, and exited 130 after the driver canceled its own probe at 30 seconds. Checking the live roster afterward found no grant or waiter for that PID. No exclusive marker was created and the run history landed in ticket output. Roster inspection showed ordinary retained grants carry a rebuild scope identity even outside a booked rebuild. The deferral guard now distinguishes that identity from a booking, so the label alone leaves an ordinary shared grant eligible for native observation.

- [Physical writer interoperability](🗑️generated/routes/capacity-shared-cross-language.log)
- [Retained gate suite](🗑️generated/routes/capacity-shared-retained-gate.log)
- [Public coexistence driver](qualify-shared-capacity-writer.ts)

- [Public same-store coexistence evidence](🗑️generated/routes/capacity-shared-public-positive.jsonl)
- [Read-only recognition of the live default store](🗑️generated/routes/capacity-shared-live-read-only.log)

- [German native cancellation on the normal live store](🗑️generated/routes/capacity-shared-default-live-public.json)

The private post-refinement CLI relink ended when its stale scheduler library did not match the live CLI source. The registered af79 build independently passed public sealed Rust verification in both languages on a freshly bootstrapped shared directory. The native public coexistence evidence above keeps the earlier focused binary's identity. A new complete native verification run on the default host has not been observed. [Registered af79 shared-ledger route](🗑️generated/routes/af79-public-sealed-run-routing-shared.log)

- [Private relink attempt](🗑️generated/routes/capacity-shared-public-label-link.log)
- [Initial native Rust suites](🗑️generated/routes/capacity-shared-final-unit-tests.log)
- [Shared-gate authored input hashes](🗑️generated/routes/capacity-shared-materials.txt)

## Parentless graph admission

The physically funded graph reservation failed after selection. The dedicated receipt requires the canonical `graph-plan` label, and the request constructors omitted it. The selected grant copies its label from the request. Both constructors now emit the same label. The receipt still verifies the physical selection, funded memory floor, retained booking, exact process identity, and attachment mode.

The updated language-neutral case reproduced the missing label and then passed in both TypeScript tests with 14 assertions. The native request suite passed 12 tests and the native selection suite passed all 16. The parentless graph test observed its funded reservation and label on the physical grant, launched the owned child with that exact reservation, observed exit 7, and retired the grant and waiter. The verifier rebuilt the current request, ledger and selection with the registered af79 dependency closure. [Native graph acceptance](🗑️generated/routes/capacity-graph-label-af79-proof.log)
