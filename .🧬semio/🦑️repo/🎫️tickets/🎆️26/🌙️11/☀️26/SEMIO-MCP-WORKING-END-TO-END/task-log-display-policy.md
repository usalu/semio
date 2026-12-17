# Task Log Display Policy

Restored the missing closed display policy used by the real task-log follower. The line prefix limit is 65,536 UTF-8 bytes, matching its existing maximum read chunk and bounding the retained in-progress display line; truncated lines carry an explicit marker. This is a display bound and does not change the durable task log.

The new test uses the existing language-neutral stream fixture (3.6 MB of UTF-8 in one line), invokes the actual file follower, and compares its retained prefix to an independent SQLite byte-substring result. It also checks the later unterminated line, tail, read size and absence of replacement characters. It failed before the schema existed and passed after the repair. No heavy build or live state change.
