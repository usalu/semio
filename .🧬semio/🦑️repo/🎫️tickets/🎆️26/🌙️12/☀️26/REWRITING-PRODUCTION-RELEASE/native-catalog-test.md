# Native catalog oracle

The repository-managed Bun native catalog tests run after deferring the generation import. The native entrypoint suite passed its two tests and 31 assertions (20261226T230905861Z-2350-k0x4xe).

The independent registry suite previously launched Cargo without the managed compiler ingress. The scratch crate now gets its own offline lockfile through the repository Cargo ingress, then runs the same Rust parser and renderer-catalog assertions. The TypeScript and Ajv cases passed. The managed Rust oracle reached its host-memory admission and timed out before it ran (20261226T231002848Z-6992-veuv3h).
