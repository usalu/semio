# Native MCP Shared Stream Capture

The MCP process runner kept bytes for structured decoding in a head buffer and also copied the overlapping bytes into its diagnostic tail ring. The ring now stores only bytes beyond the captured head. If the diagnostic tail overlaps the head, text rendering reads its corresponding suffix from the retained head. Structured byte capture, diagnostic truncation, UTF-8 replacement, NUL filtering and process ownership keep their prior behavior.

The neutral `build-output.json` fixture now checks seven cases and the number of bytes retained in the ring. It covers head-only streams, ring-only strings, a UTF-8 sequence split between head and ring, a diagnostic tail starting inside a multibyte character, NUL filtering, and zero limits. Python reconstructed the same head and tail directly from the byte stream and independently counted the expected post-head bytes.

Repo capacity run `20261217T051023720Z-96193-9xm5li` exited 0 with a 384 MB reservation. The Rust capture test and independent Python oracle passed all seven vectors. The same run linked current native MCP source and passed the remote-cache structured response and Ajv wire regression. The proof did not measure installed memory or latency.
