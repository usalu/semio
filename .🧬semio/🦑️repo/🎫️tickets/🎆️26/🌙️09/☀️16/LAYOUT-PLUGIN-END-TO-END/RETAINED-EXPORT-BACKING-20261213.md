# Retained Export Backing

The live Layout retained-wire constructor no longer allocates the full decoder Vec before its Original Source turn. The decode step now calls the existing retained work ledger through admit_original_byte_backing, which checks the declared maximum, cancellation and a full capacity grant, then records actual allocation under the Source effect. Existing incremental page copying follows only after backing admission; existing job close retains and releases the actual allocation.

The same helper can be called for a later Original collector when a single turn can fund its whole contiguous backing. It does not gather image pages or issue a host. The wire command maximum is 4096 bytes; a future 64 MiB image may need a different Source quota or paged design if a turn cannot fund that capacity.

The retained-wire factory fixture now asserts no eager backing. Six neutral cases cover zero length, insufficient funding, funded allocation, over-limit, cancellation and incompatible existing capacity. RETAINED-BACKING-SQLITE.py independently models the decision and passed six cases. Rustfmt parsed the changed files but its formatting check failed on formatting differences. Rust typechecking and runtime tests were not run because workspace dependencies remain unavailable.
