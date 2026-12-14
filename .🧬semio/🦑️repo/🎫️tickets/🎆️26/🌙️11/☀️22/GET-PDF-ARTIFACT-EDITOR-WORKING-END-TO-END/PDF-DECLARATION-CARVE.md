# PDF Declaration Carve

The ticket-local `carve-pdf-declaration.py` prepares an isolated source overlay for a managed build. It moves compilation ownership of the unchanged PDF declaration into a library, preserves both standards' declaration registrations, retains the aggregate's public declaration exports, and rewires all seven editor types to their existing owning crates.

The generator refuses the shared worktree, checks staged source preimages, and validates TOML syntax and output path lengths. An in-memory dry run against the preserved stage produced eleven files and 40 direct dependencies for the declaration unit. Every generated local dependency path resolved. No build was launched; this does not establish that the new unit fits the available memory or that the Rust graph compiles.

Validation requires the owned Cargo graph and lock checks, the existing schema-derived format and codec-hash tests, registration parity for schemas, inference, composers, validators, languages and document dialects, the existing 1.4 and 1.7 SQLite dialect round trips, and all seven editor end-to-end paths. The declaration file itself remains unchanged so its original descriptor constructors and registered codec implementations are retained.

The sparse-stage adaptation reads staged files first and the live workspace second, validates registered base blobs, and refuses stage writes over 256 UTF-16 code units. For stage n, the longest affected relative path is 124 units; two staged paths are 260 and 257 units. A content-addressed ZIP bundle mode avoids materializing those paths. Its eleven candidate and preimage digests were independently verified in a temporary bundle, which was removed.
