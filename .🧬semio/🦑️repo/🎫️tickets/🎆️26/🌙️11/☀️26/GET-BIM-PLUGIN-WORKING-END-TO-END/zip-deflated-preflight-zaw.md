# Canonical Deflated ZIP Metadata Preflight

The `🗑️generated/zaw-zip-preflight` two-file stage preserves the existing method-8 ZIP format; stored method 0 would change BCF bytes. It scans borrowed raw bytes in bounded turns for CRC and returns fixed local and central header arrays using the caller-provided, independently measured canonical compressed size and offset. A fixed end-record builder completes the metadata seam without an archive or second body buffer. The staged Rust test compares full local, central and end bytes with the existing writer using the neutral ZIP corpus.

The caller must still obtain and bind the exact canonical compressed count, stream the same compressor output, own the names and central records, enforce retained grants and retirement, and connect the result to BCF. This stage does not do those things or provide mounted BCF output. The Rust test has not been compiled or run.

Independent Python standard-library struct/zlib/zipfile assembled and decoded all seven deflated corpus entries, including UTF-8 names and empty input, in run 20261212T082309125Z-54145-641sv0. Python validates the format and vectors, not the uncompiled Rust implementation or canonical first-party deflate bytes.
