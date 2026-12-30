# Executable receipt contract

The workspace store receipt schema, encoder, writer and verifier support explicitly attested executable paths. Paths are workspace-relative, sorted and unique; each belongs to one workspace entry and Rust entries cannot declare them. The writer takes absolute `executablePaths`, requires regular files and POSIX execute bits, and records the paths without changing content digests. Verification checks the declared files and their execute bits on POSIX, skipping mode checks on Windows. Fleet restoration and native tool callers are owned separately.

The language-neutral path fixture and Ajv oracle, writer checks, and existing receipt regression passed 26 tests and 1276 assertions in `20261226T234144717Z-37903-wfixu6`. Additional overlap, duplicate and relative-path rejection cases passed in `20261226T234211965Z-42583-1vyn5x`.
