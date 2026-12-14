# ZIC ZID Attachment Replay Review

Read-only review of donor SHA 5a9e860e35cddcdf3d71cbfb2a3ecf694926b94ef6d2976070d11698102c5a38 and replay SHA 5a8848ea56de21c9c7a36593b53b2945d77e3e661a6d4d3eb2cbe12fec749bbc; no build.

The source-value check still occurs only after append: the donor’s verified_id_step compares source bytes against a committed writer row, while the public receipt constructor accepts an arbitrary entity buffer and the writer append verifies only property name and typed value shape. A forged matching-shape row can mutate the graph before the later check fails, with no rollback. A paid source-bound comparison and unforgeable writer admission must precede mutation.

UTF-8 source bytes are now assembled without the prior ASCII refusal; final conversion assumes the source provides its original valid byte sequence. The byte comparison retains a pending expected byte across a denied writer read. This source review does not establish runtime tight-grant or stale-row behavior.
