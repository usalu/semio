# Section contention and dispatch review

The four-object review bim-section-contention-dispatch-review.json has SHA-256 ac9c701fd65f0ea170163512b51f97ead5371e3582bfba3feba5ec90aa69fede. PlayApp and underlay preimages are the cold-dispatch objects; the factory preimage is Sheet draft 656e2c8d3b19b10564683f59d08616f51790ac755b4e8b13afe3c831a58048a0 and the unit preimage is from cold dispatch.

Queued requests reask the owning instance, contention in render wakes it, and an existing pending request does neither. Claim contention reasks and preserves any refused-dispatch retry. The claim uses the exact render-operation instance ID and the current roster. A dedicated Section factory provides 1024 work units. Attachment happens on a funded work step, borrows the typed command identity, and retries owner contention; an unattached close requests redispatch.

The refresh route polls and publishes pending effects before rendering. Later maintenance consumes the reask and retains the pending-effects cell; progress depends on that maintenance turn and on Pending work being re-polled after contention. A 1024-unit budget does not itself establish a maximum ID length. The owner and synchronized wake reviews are prerequisites.

Governed Bun run 20261231T172854805Z-24395-j233xx passed 3 tests / 29 assertions, including exact source hashes, preservation of the Sheet command body and Rust syntax parsing of all four postimages. No Rust compilation or mounted execution was performed.
