# Topology browser link

The scene imported a named export from a CommonJS topology validator. Migrated the canonical validator to native ESM and updated the scene import; both existing validator functions and all validation behavior remain intact.

A lightweight browser-target Bun build exported both functions. The existing cube and cylinder fixtures passed validation and a malformed value was rejected. The complete production browser link was not run here.
