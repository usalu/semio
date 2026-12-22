# Retained playground capacity prebooking

`repo capacity run --help` documents `--memory=<megabytes>` as a machine-wide reservation carried to its command. The registered native request parser turns an explicit memory argument into `Request::exact`, with `retain_reservation: true`, one job and that memory as its minimum and requested amount. This is a genuine external owner, not a manually set grant environment.

The playground root declares `retainReservation: true` and a 1,024 MiB prior, potentially raised by measured root history. `reserveRootCommandCapacityV1` reuses an inherited live grant only when it is retained and at least the root's required amount; otherwise it removes that inherited grant from its child environment and requests a fresh root grant. Thus a verified 4,096 MiB `capacity run` grant can be reused by this root if the learned root requirement does not exceed it. The active cut and live root capacity owner have identical SHA-256 `12482752c574e92ab433ba875a918952499f2553f3ecd7b08d39e7de836ddfa5`.

For a verified live inherited grant, native Cargo admission uses the borrowed policy path and a physical ancestor scope; the scoped Cargo invocation gives `scope.reserved_megabytes()` to `CargoChild::configure_observed`. The retained Cargo session attaches that value as the compiler broker parent allowance. Its broker caps the aggregate unit budget by the parent allowance and physical capacity after reserve. The held and live native tool-admission and session sources match by digest. This establishes a supported route for the outer booking to be borrowed by descriptor Cargo rather than an automatic second root booking, contingent on the actual live issuer, verified physical ancestry and unchanged effective environment. It does not prove that every other stage avoids separate independent grants.

A future conditional command, with the exact request and any separately validated authored child declaration from `📓️retained-resume-recipe.md`, is:

```sh
repo capacity run --memory=4096 -- repo ./📜️script.ts dev playground stdio-pdf-1-7 react prototype --source-cut=2aba05853cf22c96d98aabb91900c3e8bf67d0035afa9d703e118bd23b5d4e70
```

This may wait for 4,096 MiB before starting and does not guarantee no linker growth: a higher learned root request prevents reuse; physical reserve, other concurrent units and compiler accounting constrain the available pool; a changed or unverified ancestor/plan can be refused or separately admitted. Confirm the actual root grant and broker allowance in that future launch rather than assuming the wrapper transferred. No product, nested capacity run or test compilation was launched by this audit; the live retained retry remains untouched.

The full future command, with the exact source-bound native child declaration, is:

```sh
if declaration="$(repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/resume-declaration.ts')"; then
  SEMIO_SCRIPT_CAPABILITIES="$declaration" repo capacity run --memory=4096 -- repo ./📜️script.ts dev playground stdio-pdf-1-7 react prototype --source-cut=2aba05853cf22c96d98aabb91900c3e8bf67d0035afa9d703e118bd23b5d4e70
fi
```

The helper requires the exact workspace and refuses a received invocation, existing authoring declaration or `SEMIO_LAND_CACHE`; the wrapper must inherit that same environment. No `--grant-retained` flag is necessary or documented: explicit memory is retained by the actual parser. No `--priority=interactive` flag is documented. The authored `SEMIO_HOST_CAPACITY_PRIORITY=interactive` is recognized for queue ordering, but this recipe leaves priority unmodified; no claim is made that priority changes cannot affect other queued or pausable work.

Read-only status run `20261220T232433643Z-89140-9gxveu` observed −1,174 MiB headroom and three waiters. The coordinator's later sample was +587 MiB; neither sample has room to admit a new 4,096 MiB reservation immediately. A queue outcome is expected at those snapshots, subject to the live gate's full memory, swap, fairness and load decision. The `--charges` status probe timed out after 25 seconds; the ordinary JSON status succeeded. No admission attempt was made.

The inner `withRetainedPreparationOverlayV1` still validates the full digest, genuine issued invocation/control, held snapshot and overlay, and selected preparation closure. The wrapper supplies capacity, not source authority. In a future launch, correlate the outer capacity grant's holder and process ancestry with the playground root and its Cargo child in read-only `repo capacity status --json`, and inspect the descriptor Cargo broker's reported parent allowance. A single outer retained grant, no separate `root:dev playground` grant during its active scope, and a 4,096 MiB broker allowance support reuse; absence of a second grant in one snapshot alone does not establish a verified ancestry receipt. If those observations do not match, do not claim no second booking or transfer.

## Standby front-door admission

The coordinator's real standby run `20261220T232519811Z-91905-l734ym` is waiting on a 512 MiB interactive retained command request. Native read-only process inspection (run `20261220T233528675Z-34842-fglwfb`) shows PID 91979 is the `--execute-scheduled-capacity-run-v1` worker of PID 91905 and still has `--memory=4096` in its actual argument vector. Both processes run the same installed repo executable. The waiter's actual ledger request in `20261220T233500830Z-32723-7mj68b` is 512 MiB; it is not the final requested reservation.

The current native worker parses the original exact 4,096 MiB request, then `schedule::run` invokes `fingerprint::observe` before it submits the scheduler ticket or executes the command. That observation asks `fingerprint_reservation(Some(4096))`, the lesser of the request and authored `fingerprintMegabytes` (512); it creates a fresh `--memory=512 --class=interactive` bounded `Launch::Capture` grant. The observation scope returns and retires before the scheduler ticket and `execute` submit the separately preserved original exact request. `schedule.rs` assigns that original exact request an explicit 4,096 MiB estimate. The current evidence therefore supports a temporary fingerprint gate, rather than a 512 MiB replacement for execution; it remains to observe the later actual 4,096 MiB grant.

No documented capacity-run flag was found to bypass the fingerprint and queue the execution request directly. The ordinary public command is the supported path inspected here; setting unsupported internal switches or bypassing the scheduler was not tested or recommended. No process or source change was made.
