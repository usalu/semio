# Signing Fingerprint Reader

The machine state reader exposes only the public SHA-1 fingerprint from the closed version 2 state on Darwin. It follows the bounded physical descriptor pattern in the native installation verifier and checks path and descriptor identity before and after the read. The 8192-byte state limit accommodates a macOS 1024-byte path even when every byte requires a six-byte JSON escape, plus the 64-character common name, fingerprint, dates, JSON fields and separators. The writer refuses a larger record.

The focused machine reader test passed through registered light Bun with eight assertions, including an independent Python oracle and missing, malformed, oversized, directory and otherwise-valid symlink cases. The release cache test could not run because its existing `cache.json` fixture is missing.
