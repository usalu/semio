# Playground Root Capacity

The authored resident playground root grant is 1024 MB, independent of compiler-stage grants. The observed root reached 1729 MB during retained model/provenance work and the memory warden cancelled it.

`repo capacity run --memory=2048 --jobs=1 -- repo dev playground bitmap react prototype …` is a supported retained outer reservation. The root admission explicitly reuses a live inherited retained reservation at least as large as its own authored request, avoiding a second root reservation; nested stages may still book their own capacity. The outer request remains subject to ordinary managed queueing.

A durable owner-side improvement is to account the expensive model/provenance operation explicitly: acquire or grow the actual owner grant with cancellation before the bounded work and shrink or transition to a serving charge after completion, instead of permanently increasing every playground server. This is a design finding, not a verified change.
