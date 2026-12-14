# Pixels Codec Source Boundary

The signed source cut 7d87d8e2c4f5 rejected `semio-framework-pixels-codecs` at 272,554 authored bytes against its 262,144-byte ceiling. VP8L is an independent first-party owner using the shared value crate; its existing tree now belongs to `semio-framework-pixels-vp8l`, and the codec facade reexports that crate as `vp8l`. No decoder source or public type is duplicated.

The current VP8L tree contains nine Rust files, 104,081 bytes and 1,386 physical lines, below the new package’s existing-style ceilings of 262,144 bytes, 32 files and 4,000 active lines. Removing it from the signed cut’s codec closure leaves approximately 168,473 bytes before the short facade change; live closure admission remains authoritative.

Repo-managed Cargo refreshed the framework lock. The focused offline VP8L native suite passed all 20 tests (run 20261212T192242798Z-5932-z00hoo); other consuming workspace locks must be refreshed by their normal managed capture.
