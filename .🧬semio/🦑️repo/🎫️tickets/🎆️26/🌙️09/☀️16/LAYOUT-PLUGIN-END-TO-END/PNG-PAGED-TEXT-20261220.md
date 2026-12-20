# Paged PNG Text Projection

PagedPngDataUri implements Utf8Text using the backing list's page extent and borrowed contiguous leaves. It validates each requested leaf as UTF-8 and does not assemble or scan the full URI. The new Rust law compares text chunks and their underlying addresses with the existing neutral Base64 vectors.

Node's built-in Base64 implementation independently reproduced all five URI vectors. Pinned nightly rustfmt parsed the module and test but returned 1 for formatting differences in the existing source. No Cargo build was started, so the Rust law and compiler result remain pending.
