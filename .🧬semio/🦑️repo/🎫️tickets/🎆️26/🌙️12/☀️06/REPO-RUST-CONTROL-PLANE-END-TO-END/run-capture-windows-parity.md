# Windows ordinary run capture parity

The recorded Windows launcher already creates stdout and stderr pipes before spawning the runtime into its Job Object. It takes both child pipe handles after the spawn succeeds. Its unrecorded path waits directly, and a spawn failure settles before either handle exists. Only the recorded, successfully spawned path now publishes two supervisor-pipe route facts.

The launcher delegates its existing handles and wait result to the same run-record pipe capture routine used on Unix. The Windows console guard and Job Object still own the child lifetime. The shared relay uses the existing Windows pipe polling, drain boundary, forwarding order, and bounded log copy. A pipe begins pending, and a failed wait leaves coverage unknown unless a directly observed loss already establishes partial coverage. Only explicit EOF and successful writes allow complete coverage. Capture metadata lives in the ordinary run record.

The archive-backed host Rust check passed 5/5 in `20261216T121323254Z-25654-bgfk8c`. It drove actual preinstalled child pipes in the shared method for a verified and an unverified wait, exercised the 24 neutral stream facts, and reran the mixed-stream exact log, cancellation, spawn failure, and shared log-cap checks.

The metadata check passed for `x86_64-pc-windows-gnu` and `x86_64-pc-windows-gnullvm` in `20261216T121545797Z-35848-x5c0e3`. It mounted the actual Job Object, console, storage and relay sources and type-checked the launcher and capture delegation from the live source. Its small test harness substitutes record JSON and publication, which the host suite exercised through the real record owner. It used the existing ambient nightly Windows std archives. The scope was metadata only, without linking or executing a Windows binary. Console behavior and archived bytes on physical Windows remain unverified.

The shared schema stays the ordinary capture authority. Two neutral cases add the exact pair of preinstalled pipes at the owner drain boundary and after an unverified wait. The independent SQLite oracle reproduced all 24 stream facts and Ajv rejected seven impossible records in `20261216T121621785Z-36864-9cft7k`.
