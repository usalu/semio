# Draw Member Wire Retirement Loan

Prototype cut `6e162de95a43` reported two unresolved imports and two resulting missing `with_retirement` methods in Draw editor member-wire. Both imported symbols are defined by the native decoding loan owner; the compiler confirms the trait is implemented. The member-wire manifest now declares that owner directly. Existing decode and retirement bodies were not changed.

The five lockfiles containing this package (Draw and Layout artifacts, Layout bridge, Hub and fixture-sweep) now contain the loan dependency edge; each already contained its package. All five parse as TOML and contain the expected edge. `repo limits --strict` reports nothing near or over limits for the manifest. No Cargo compilation was launched by this repair; the coordinating agent owns the successor build.
