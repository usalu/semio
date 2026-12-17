# Darwin Rust Detached Receipt Adapter

The substrate receipt adapter reads a staged birth receipt under the original Native storage reservation and the child-specific kernel-exclusive writer. The receipt purpose, owner and byte bound are authored in `compiler/🍎️substrate/🌱️birth/🧾️receipt/🧬️schema/🔣️.json`. Its policy digest includes the birth protocol and the existing Native funded-child minimum metadata charge.

The adapter needs a reserved `compiler-state` child, an exact funded charge, the declared sibling directory, the original writer and the expected birth intent. Native storage read custody holds the source journal and revalidates the parent. The adapter opens the bounded original receipt and the detached backing descriptor, compares receipt data with the live backing identity and physical allocation, and rechecks both identities before returning. Its output contains only the receipt digest, backing file identity and Native allocation ID.

## Physical Parent Custody

The proposed staging location `.cache/b/.rust-substrate` has no eligible physical Native storage parent in the current repository budget. The Native sibling owner only funds a child named `<owned-parent>-<40 lowercase hex>` adjacent to a verified partition. The original parent reservation must cover the child's backing limit and the funded metadata charge. The reservation also binds the exact child directory, geometry and policy digest. Allocating a Rust sibling from `.cache/b/r/m` would assume the very backing that fresh issuance must create.

The remaining production step is to declare an eligible physical parent, an admitted sibling path, and a distinct funded backing charge under the current 96 GiB logical Rust budget. Only that owner can bind the existing detached command capture to an issued reservation and the child's writer. The existing Darwin birth guard rejects a 96 GiB physical extent before any platform-port or command call because the Native image birth cap is 32 GiB.

The receipt adapter observes a regular detached backing file and its allocation. Device-format, APFSX personality, attachment state and target publication require the platform owner. This change performed no live mount, capture, publication, budget change or access to the canonical Rust directory.

## Verification

The portable fixture recovers a genuine Native reservation from an isolated journal checkpoint and acquires the original kernel-exclusive resource lease. It uses a 64 MiB fixture backing ceiling and the authored 65,536-byte Native metadata charge. The plain fixture file provides live descriptor identity and allocation observations. SQLite independently derives the expected receipt decision for the same eight neutral rows. The refusals cover foreign owner and policy, a different sibling and writer, a different receipt intent, a replaced backing identity and an armed receipt.

Run `20261217T020231201Z-9143-d6t6g5` passed both the receipt and detached-birth suites with 152 assertions. The birth suite includes the 96 GiB zero-port-call refusal. The commands used ticket scratch and removed their per-case fixture directories.

Relevant Native authority observations include sibling placement in `20261217T015023311Z-99114-aqa9r8`, read custody in `20261217T014957764Z-98786-9ndmv9`, reservation recovery in `20261217T015252373Z-1619-tv9pqd`, and the funded-child charge in `20261217T015752708Z-5495-w64tph` and `20261217T015820468Z-5740-688cj8`.
