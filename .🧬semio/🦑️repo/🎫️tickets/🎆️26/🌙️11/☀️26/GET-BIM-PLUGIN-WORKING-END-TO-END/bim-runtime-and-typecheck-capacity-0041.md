# BIM Runtime Progress

At `20261210T004152398Z-71298-luowvj` the browser pass was live with 588 completed units, 391 reused, one compiler unit running locally and one on the fleet. Stdio native request `20261210T002526727Z-25171-4d5ner` and native House request `20261210T003127016Z-36342-l8lfsf` remained live in the host queue. The held browser source process and publication watcher were also live. There is still no final BIM package, browser result, Stdio result, or native window.

## TypeScript Edit-Health Memory

The proposed and focused-tested edit-health change now sizes from the schema-authored minimum and the existing scoped, learned peak model. This avoids making the general 60%-of-host TypeScript heap ceiling the default reservation. On the 16 GiB Mac a cold request has a 4,096 MB chosen V8 heap and 4,608 MB total reserve. A synthetic history of five successful 5,567 MB peaks resolves to a measured-peak request of 6,554 MB, and a 6,042 MB heap, under the existing class share cap. Both normal and native-helper compiler custody use the selected heap and exact owned process identity. The focused run `20261210T004130803Z-69417-erogxl` passed 9 tests and 35 assertions. Full project typechecking, the long-running replica daemon, and live changes after this focused run still need their own verification.

## Replica Merge-Base Custody

The server-origin journal confirms the server reasserted the baseline for all three worker files about 6.77 seconds after receipt. The server PUTs identify each rejected worker hash as their base, and the sender's previous events identified the original baselines. Both directions were based. Replica implementation work is scoped to retaining and validating winning-event ancestry through the two receiver families and their persisted state. No shared protocol, daemon setting, or server data was changed for this investigation. [Exact events and proposed acceptance predicate](stdio-replica-event-base-0035.md)

## Broader Edit-Health Verification

The separate echo-revert schema update landed at 16:43 Pacific. The resumed real adapter check passed `20261210T004342633Z-81766-zzwuyd`. The full edit-health fixture run `20261210T004356606Z-83024-iatmea` completed 47 of 48 tests. The TypeScript inheritance and measured-reservation cases passed through the full adapter. The failure isolates a Rust admission-timeout bookkeeping bug: the next check received only the newly arrived file, dropping the originally blocked file. A focused fix investigation is active. No full TypeScript project check or daemon restart occurred. [Echo schema evidence](edit-health-echo-schema-0043.md)

The general repo installer was observed with live Cargo and rustc under source root `5c8aa6229647…` (process census `20261210T004319414Z-79152-9b89w6`). That actual cut contains the older Stdio worker already verified by hash. No installer was canceled or duplicated. At `20261210T004431501Z-85841-aa10qn` the browser run reached 611 completed units, with the native House and Stdio handles both confirmed live in Warden's queue. No acceptance result yet.

## Admission-Timeout Retry And Live Capacity

The edit-health checker now retains the original Rust batch when the typed capacity waiting phase expires, combines it with newer changes, and applies the existing queue ceiling and minimum retry gap. Full run `20261210T004532659Z-89483-re15hf` passed 50 tests with 342 assertions. An independent post-run fingerprint check `20261210T004623566Z-92334-m28p48` matched both tested live files. [Retry details and patch](rust-capacity-retry.md)

The same inspection showed the actual BIM compiler pass at 641 completed units, 406 reused, with one active unit locally and one on the fleet. Its final link has yet to complete. Polls of the exact native House and Stdio launcher sessions found both still waiting for Warden, with no second launch and no acceptance verdict.
