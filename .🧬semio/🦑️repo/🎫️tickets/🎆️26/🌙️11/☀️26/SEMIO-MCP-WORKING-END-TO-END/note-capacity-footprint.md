# Note Capacity Footprint

A read-only capacity sample reported the live `workspace:components` grant for PID 79168 observing about 5,682 MiB, with 1,075 MiB reserved. A simultaneous independent PPID traversal and Darwin `proc_pid_rusage` flavor 4 reading found about 5,674 MiB physical footprint in that exact process tree versus about 1,667 MiB summed `ps` RSS. One process had already exited while sampled. The kernel footprint is the currently charged footprint, not a retained high-water mark; it includes compressed and swapped process memory.

The principal difference was PID 86138, the live Bun `nx.js run workspace:components ... describe note` process: about 3,199 MiB charged footprint versus 284 MiB RSS, repeated at about 3,200 MiB. Its live descendants include the Nx executor and the descriptor Cargo command. This is the actual Note tree rather than an unrelated attached process. The repository native-footprint owner reads the same kernel `ri_phys_footprint` field; the existing owner tests compare it with macOS `footprint`.

No authored command was found to trim or lend this live Nx process without disturbing its in-flight task. Normal task completion releases its processes; the warden's physical-memory and cancellation protections remain active. No process, grant, cache or setting was changed.
