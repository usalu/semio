# MCP compiler parallelism observation

The MCP prototype staging command holds a one-job, 1519 MB host-memory command grant. Its normal artifact staging path calls the standalone native Cargo builder. That builder independently acquires compiler CPU capacity, passes the acquired parallelism to the Cargo job pool, and uses the compiler admission broker to bound actual execution and memory. The command grant and compiler lease are different resources: the growth owner documents that nested Cargo can acquire additional capacity.

Read-only process census 20261221T012815447Z-17246-y30zor observed five Cargo wrapper children and one active rustc. Allowlisted process configuration 20261221T012833246Z-17728-n9qyau observed SEMIO_COMPILER_PARALLELISM=5 and job flags of five. Repo lease status independently showed the same staging PID held five exclusive semio.compiler.cpu/v1 slots and the shared compiler capacity lease. A separate cargo-growth grant was present. Thus the five Cargo slots were issued, not an unexplained inherited pool; five waiting wrappers do not establish five running compilers. No patch or live process change was made.

The relevant owners are the MCP capacity scope, the MCP staging artifact, native-build/🟦️.ts:1404–1439, and native-build/🌱️growth/🟦️.ts:10,96–116. This is a point-in-time census, not a proof of every subsequent admission.
