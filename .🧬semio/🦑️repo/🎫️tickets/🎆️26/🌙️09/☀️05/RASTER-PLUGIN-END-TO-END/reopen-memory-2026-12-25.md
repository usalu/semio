# Copies alive while a saved photo reopens (read on l2n; nothing measured, no patch)

Found by reading the archive load (`🪜️maintenance-ladder`, hydration):

1. **Command pages** of the archive (44 MB for a 4 MP photo): how long the command custody keeps them I did not trace.
2. **Parent input** `DocumentArchiveParentPages { pack, spr }`: `pack` is moved into the hydration; **`spr`, the history wire, stays** until the parent is closed, although the history is already decoded from it.
3. **Decoded history**: every edit keeps its forward and inverse operation bytes for the life of the document.
4. **Mutation receiving**: the paged byte field (16.8 MB).
5. **Mutation**: the converted `Vec<u8>` (16.8 MB), a second copy while 4 is not yet retired.
6. **Snapshot asset**: the applied image.

**Candidates, smallest first:** retire `spr` as soon as the decoded history is complete (needs checking that `parent.digest()` and the receipt do not read it later); retire the receiving cursor's paged field before the mutation is applied. Neither is verified safe, so no patch. The 21× of 357.8 MB against 16.8 MB is not explained by this list.
