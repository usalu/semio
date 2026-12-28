# Process IO and received-pool preflight

The Process IO crate directly includes exchange and hubs sources that import stdio semio base and brep. Added the existing workspace dependencies to its manifest and the corresponding sorted edges in the Hub and standalone Process3D lockfiles; both package records already existed. Following the editor consolidation by the other worker, removed the obsolete direct loan dependency from the editor manifest and both editor lockfile entries; process3d-edit-store retains the loan dependency. Static checks find each expected edge once and sorted. No Cargo compile or unlocked fallback ran.

The missing Nx received-pool module was recovered byte-identically from g1-m02 and g1-m11 (both SHA-256 d4e4b7f581b0f249a153b51c242b398bd9b4ece5df8ac0b2d87431d1e4fcb378); the g1-m02 parent source and both peer tests match live. Its missing synthetic four-case fixture and schema were restored from g1-m11, whose test matches live. Focused Bun run 20261227T042309813Z-10676-61s0qo passes two tests and ten assertions, including the exact parent binding refusal.

The browser birth module appeared in live shared work while investigating; its bytes and parent differ from the checked g1-m02 revision, so it was not overwritten.
