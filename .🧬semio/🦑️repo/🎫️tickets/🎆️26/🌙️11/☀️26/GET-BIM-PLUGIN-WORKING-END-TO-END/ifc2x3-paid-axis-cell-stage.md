# Paid IFC axis cell stage

Private delta `ifc2x3-paid-axis-cell-2203-delta` has manifest SHA-256 `199e9d8309d243b9cd54b735f86390e495bb563bd8586b984421ccac17aaee89` and writer postimage `11a84f385ec5ab663eee16d1e5792222cced1495f11ebfd97aa06211ac99c0a4`. Source hashes, exact predecessor and retained read, origin, graph, paid reserve/append/loan, and retirement anchors were checked. Rustfmt parsed the postimage. The framework code has not been typechecked or executed.

This changes the real axis consumer to a one-item PagedList and preserves its writer-scoped authentication, predecessor and cancellation retirement path. It funds reservation and transfer through the framework effect and charges the mutable lookup path before lending the donor. An unallocated local donor is reconstructed after denial.

The other families remain inline, so this is not a complete bounded writer or complete export. Runtime denial/replay, capacity failure, cancellation and actual size validation are outstanding; the separate list fixture has not been compiled. In particular, audit the temporary donor on all effect failure paths and the controlled paged-list retirement before any composition.
