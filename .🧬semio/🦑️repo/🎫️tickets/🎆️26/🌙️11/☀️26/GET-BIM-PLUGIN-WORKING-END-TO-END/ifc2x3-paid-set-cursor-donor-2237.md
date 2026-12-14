# Paid set-cursor donor

Private delta `ifc2x3-paid-set-cursor-donor-2237-delta` has manifest `47eb4283b08603c79e86a3b1fed8e0e4285fea9b0cca37da1acc3acb4d38c891` and postimage `c8fe052dd365f252672e657ff105573c765ee55f61b5655e2bad95b6c29b34a4`. It uses exact 2237 writer preimage `0676e5504f13362cbbcd765a0ed7458ee5df1feb918e78a4be1bd0b425953976`. Hash, five set-cursor callers, donor scope, graph append, and RetireOwned anchors checked; rustfmt passes. No compiled or runtime checks.

Each set cursor now holds a one-item paid page for its simple donor; both active and retirement instances thereby avoid embedding the donor body. The cursor continues to own the page, so its derived controlled retirement must drain the page and any nested donor before completing, including a reserved empty page after cancellation. Normal source, shape, IDs and graph checks remain in the copied paged helper. No borrowed page address crosses a turn.

The new helper currently duplicates the unchanged direct-slot property-set helper. The coordinating lane is introducing a shared paid donor-slot primitive and should replace this temporary duplication during composition. It is not a public compatibility API. Exact compiled size, retained-work accounting, graph parity and cancellation require integrated execution; this delta alone does not establish a bounded writer.
