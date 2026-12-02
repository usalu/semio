# DB Journal Transport Retirement

The DB sink lends its real Address as a transport pin. After the journal body and cancellation capability have retired, the commit accepts only an Address with the same mailbox allocation and bound generation. It returns its own alias under a copy-byte grant and one recorded Work unit while the borrowed sink pin keeps the mailbox backing alive, so the release receipt is exactly zero. Pending or failed bodies never expose the transport return demand.

The independent actor law now drives both underfunded/funded and underfunded/cancelled decisions through full terminal closure. It exercises a different real mailbox pin, underfunded physical copy, denied Work and the funded zero-release return. An actor-level law separately checks same-mailbox identity and generation. Compilation and execution await the coordinated native check.

## Cancellation Allocation Custody

The journal and WAL cursor share the new opaque `WalJournalCancellation` token. Its Arc remains private to the WAL module and its public operations cannot create weak handles. A funded close can therefore distinguish returning a nonfinal strong alias from releasing the original allocation with `Arc::into_inner`. The tests cover the same cancellation signal through the actual WAL cursor, a nonfinal alias return, and eventual final release. The prior temporary weak-count check has been removed. Cancellation before mailbox submission keeps the original unsubmitted Pack and digest until bounded retirement consumes them.

The final locked, offline Rust run passed all three integration tests. Both real actors reached terminal journal custody before shutdown, with the original sink still available for the funded transport return. The run compiled the production journal coordinator, durable wire and WAL packages. It exercised the actor port directly. Full Hub assembly and journal orchestration is covered separately and remains pending.

## Refused Decision Custody

Journal admission now validates while the original Pack remains in its slot. A successful admission moves the same allocation to the actor record. An invalid digest leaves the original Pack and claim resident for close. The journal also retires the original claimed digest after successful submission. All four native actor integration tests passed after this change. The new rejection law verifies allocation pointer, length and capacity at Store refusal, the unchanged live document frontier, and complete funded retirement through the actual DB sink.
