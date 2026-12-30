# Browser archive ingress allocation preflight

The production AppChannel reply ledger sends archive commands through the
actor's existing ingress page rule. Archive framing now applies that rule to
the computed wire extent before constructing the output byte buffer or
reading the Pack, SPR or member payload. The same helper remains responsible
for validating actual ingress pages, including the existing 8 MiB ordinary
cap and specialized Load/Merge limit. Direct generic codec users keep their
existing behavior. Refusal still removes the reserved reply waiter.

The neutral fixture includes Copy above its ordinary cap, Copy exactly at the
cap with a two-byte sequence, Load beyond the ordinary cap, and Merge beyond
its own existing allowance. Protobufjs independently computes the varint
framing. The actual ledger test demonstrated a payload read before the fix
and the same page-count refusal with zero reads and zero submissions after it.
The focused ledger, archive wire and actor ingress suites passed 6/6 with 49
assertions. No transport ceiling was raised and large native Copy was not run.
See `📓️28-command-writer-preflight.md` for the distinct Rust sender boundary.
