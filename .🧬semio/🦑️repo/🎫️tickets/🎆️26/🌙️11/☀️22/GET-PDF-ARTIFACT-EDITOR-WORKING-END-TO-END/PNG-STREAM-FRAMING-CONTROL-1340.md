# Detached PNG chunk framing control

`png-stream-framing-control.py` generates zlib input row by row and frames the compressed stream as 34 independently length- and CRC-protected IDAT chunks, with IHDR and IEND. The stdlib reader checks boundaries, CRC, zlib completion and exact RGBA; PyMuPDF independently decoded the resulting RGB pixels. Capacity denial preserves the previous sink state, cancellation clears retained parts, and further feed/finish/cancel is refused after terminal state. Corrupt CRC is rejected.

Run with the ticket oracle Python via `repo tools exec --light node`. This is a detached test control, not the product encoder or a paid-work proof. The small test retains compressed bytes and final encoded output in memory; it never constructs one concatenated filtered raw input. It does not prove bounded production output storage, cancellation while a compression call is running, or arbitrary filter/alpha behavior. The output fixture is under generated and disposable.
