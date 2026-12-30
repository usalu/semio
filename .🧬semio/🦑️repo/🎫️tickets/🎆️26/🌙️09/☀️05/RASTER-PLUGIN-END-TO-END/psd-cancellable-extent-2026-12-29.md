# Cancellable PSD fixture

The neutral fixture specifies a 2048×2048 RGBA8 PSD with one editable layer and a merged composite, both PackBits RLE. It is 557,192 bytes on disk, below the current 16,777,216-byte binary ingress ceiling, and describes 4,194,304 pixels. The generator writes one 32-byte encoded row at a time through an 8 KiB file buffer; it never creates decoded planes. It regenerates `🗑️generated/psd-cancellable-large.psd` using only the durable ticket script and fixture.

Independent Bun/Node and Ajv validation inspects the PSD header, complete section and channel extents, layer metadata, all 16,384 RLE rows, their declared lengths and expansion, and the precise file size without allocating decoded planes. Generator run 20261229T223435465Z-60149-dryw8c and verifier run 20261229T223439985Z-60656-rbc4u2 passed.

This input gives the future retained decoder substantial real work, but file size and row count do not establish an observable pending state or a cancellation witness. The packed successor must pause or synchronize at a genuine admitted job turn, request cancellation through the actual UI/job owner, await terminal cleanup, and prove no publication or undo entry. No browser, decoder, or cancellation run was performed here.
