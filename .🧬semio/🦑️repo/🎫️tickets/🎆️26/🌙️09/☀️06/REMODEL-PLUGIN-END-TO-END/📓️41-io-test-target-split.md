# I/O integration test headroom

The public durable mesh-content and exchange-unit laws now use a dedicated public_mesh_exchange Cargo integration target. The public PNG import ownership law was split from the private PNG bridge test and added to that target. The private decoder/encoder law remains in the unit module. All original assertions and relative fixture bytes remain intact. Views, gallery, Viewer, runtime dependencies and Cargo.lock were not changed.

Focused repo limits reports zero over and two near warnings: the I/O host-test closure is 3,889 of 4,000 active lines and 228,776 of 262,144 source bytes; the earlier host was 3,982 active lines. Bun TOML/file checks confirmed the new target and each referenced fixture. Cargo compilation and tests were not run while the shared check is active, so integration imports and execution still require verification.
