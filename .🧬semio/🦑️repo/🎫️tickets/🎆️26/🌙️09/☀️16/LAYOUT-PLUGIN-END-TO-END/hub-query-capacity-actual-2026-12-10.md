# Hub Query Capacity Actual-Source Check

The current reserve_query_capacity body was extracted verbatim and compiled with pinned Rust against isolated fake permits, clock/check outcomes and sleep. Six neutral cases passed: immediate capacity, active slots followed by release, all slots parked, cancellation and stall while active, and cancellation before an all-parked refusal. An independent Python/SQLite recursive-query oracle agreed with the six results and poll counts.

The check verifies the real helper's control flow against stubs; it does not exercise concurrent real permits, a live operation context, the Hub, guest execution, or parked-owner recovery. Generated source and binary were removed; fixtures and scripts remain for reproduction.
