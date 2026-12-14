# Append Graph Seal Review

In sparse patch 327e855a880e35f3c4334717b774740b82c67943bb9237f6eced54a5153692ab on 3a24606055e0a366a2cdadd622cc1a4a3ce560875c10e98fb047d4a25dc35a74, OriginalIfcWriterStart::step calls try_original_graph_seal, which increments the process-global atomic counter, before charge_retained_item. A zero-item denied turn consumes a nonce without retaining a seal or writer; repeated denied turns can exhaust the finite counter. The existing denial test checks local graph_nonce remains empty, not counter stability. Arrange paid capacity/admission and CAS as one correctly accounted transition, handling contention without falsely reporting retained ownership, and add an injected-counter denial/contention fixture.

The wrapper reserve path delegates to the same ledger and quote shape, and bounded review found no other definite mutation/type issue. No build was run.
