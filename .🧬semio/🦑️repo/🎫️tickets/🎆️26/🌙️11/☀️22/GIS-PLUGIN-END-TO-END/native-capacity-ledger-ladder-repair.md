# Native Capacity Ledger and Grant Ladder

The managed `repo-mcp:install` reached the native Rust compiler in `20261220T101027593Z-58499-703zje`. Rust failed with E0433 because the capacity ledger roster called `grant_ladder::Reader` without its owning module mounted. The separate status reader already names the same public ledger module. Blocker `g1-m07-409` tracks native revalidation.

The ledger now mounts its authored ladder reader. The reader binds both records to explicit schema definitions and rejects lookup failures before reading fields. The compact schema now includes the exact closed `GrantLadder` definition from the full schema. The compact schema was regenerated from its canonical source and its equality tests now pass. The full source already included a change to the `Grant` definition that requires format 11. The format-11 revision passed 22 tests and 240 assertions in `20261220T105311918Z-70487-ryb1py`. The installed format-10 reader then refused the new records. The source format transition was staged back to 10 in `20261220T105822848Z-88098-cq3l1b` pending an installed compatible reader, which leaves the format fingerprint check intentionally red for the pre-existing Grant shape change. Existing ledger rows were left to their owners. Blocker `g1-m07-413` tracks the rollout.

The missing native test module now exercises unique JSON fields, schema rejection, projection time boundaries, priority changes and resident-service transitions. The real runtime schema suite detected the missing declared definition in `20261220T104925511Z-43613-q6vvvi`. Its focused Rust binding and declaration tests passed two tests and 41 assertions in `20261220T105021230Z-50632-ak9m7h`. SQLite independently agreed with all five parsing and seven projection cases in `20261220T105021182Z-50633-akube3`. The real native ladder tests are queued, and the repository reported an automatic installer retry already running.

### Automatic maintenance after the held signed run

Stopping the signed supervisor removed its own older snapshot writer. A later format-11 refusal still reached GIS3D and native MCP. A 27-second sampler observed the responsible maintenance grant directly, traced it to Warden PID 78629, and recorded the cache-ledger kernel digest `8a10c839f520` in run `20261220T111707657Z-68598-ugqc0e`.

The same cache-ledger owner promoted `59f7225274c9` at 11:17:39 UTC and rechecked the source without drift at 11:19:54 UTC. Independent extraction of the sealed source archive in `20261220T112020612Z-85062-5gsj40` returned format 10 for the current capture and format 11 for the predecessor. A fresh capacity sample showed no active format-11 sidecar. The scheduled maintenance path was left running with its normal account and the ledger was left under its owner.

The installer subsequently passed admission. The retained installer source `750d05e39c03` has the gate ladder mount and the context-aware queue owner, byte-identical to their live source in `20261220T112157158Z-92510-bvtrbr`. The held schema declares format 10. Until the production writers are constrained by a verified installed reader or a verified reader has rolled out, the source format must remain staged in this acceptance run. The untouched fingerprint invariant still demonstrates the pending protocol transition.

### 11:29 UTC verified release reader capability

The release receipt had an optional `grantFormat` field that neither the normal producer nor the verified installed-release selection populated. The retained release publication now reads the compact contract from the exact sealed checkout, checks the file against the snapshot inventory, and records the result in the receipt. An explicitly supplied value must agree with the sealed source. The active-generation verifier returns the field only from the release receipt bound to the selected frontend and generation, after verifying the installed executable.

The staged publication test uses different format values in the held and live source. It failed on the missing production field in `20261220T112642719Z-20161-9y4vas`, then failed on the missing capability in verified installation in `20261220T112759805Z-27130-w1gtno`. Both paths passed, including Ajv validation and a tampered installed receipt refusal. The full release and installation suites passed 20 tests and 2,632 assertions in `20261220T112908332Z-33247-1pkmrs`.

The active release compiler captured `750d05e39c03` before this change. Its ongoing format-10 release remains the immediate recovery for GIS. The verified capability is groundwork for the remaining writer integration and does not change the active writer format.

### Installed row contract during the staged source build

The live verified release still has no grant-format receipt field. Its embedded compact contract was independently extracted from the active frontend in `20261220T113220415Z-49672-394d2r`. Both this frontend and the temporarily staged source declare format 10, but the verified frontend's `Grant.priority` accepts only `batch` and `interactive` and its closed row has no `footprintUnknown` field. The source additionally accepts `lent` and `footprintUnknown: true`.

Ajv independently accepted the unchanged row in both contracts and refused each added case against the installed contract in `20261220T113239427Z-51220-ib2m3s`. A format sidecar cap by itself is insufficient. New row shapes need the new reader, or safe projection of each current wire row on initial admission and all subsequent owner renewals to the reader's verified contract. The native receipt producer can persist `footprintUnknown` during observation updates, so this is a live wire issue beyond initial TypeScript admission.

The idle graph service had zero queued and in-flight requests and no indexed workspaces in `20261220T113007720Z-38526-btwdha`. It was drained through the supported service command in `20261220T113010876Z-38947-0bobac`. The standing graph reservation disappeared in `20261220T113016521Z-39444-lbaltx`; normal on-demand startup remains available.

### 12:06 UTC native capacity crate compilation

The active normal release compiler produced fresh `.rlib` artifacts for both `semio-framework-capacity-ledger` and `semio-framework-capacity-decision` in the release lane for held cut `750d05e39c03`. Their artifact sizes and timestamps were inspected in `20261220T120612917Z-97290-tah0bb`. The held gate and queue are byte-identical to their repaired source from the earlier check. The missing ladder mount and the incomplete decision-context call sites are resolved at compilation. The build had reached 546 artifacts and was continuing downstream. Activation and the writer-format rollout remain separately tracked.

### 15:21 UTC mounted Rust grant tests

The normal focused Cargo invocation exited 0 in `20261220T105023849Z-50635-bhrc21`. Both `grant_ladder` tests passed in the mounted native ledger crate. They exercise the grant and observation projection and the closure and uniqueness of the declared ladder fields. The verified frontend still needs a successful release activation before moving the new grant rows onto the installed wire.
