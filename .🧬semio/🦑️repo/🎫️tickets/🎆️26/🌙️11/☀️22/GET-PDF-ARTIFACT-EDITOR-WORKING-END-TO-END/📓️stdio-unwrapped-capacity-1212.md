# Stdio Unwrapped Capacity Audit

Read-only inspection at 14:40 UTC. Omitting the outer capacity run does not disable capacity: root 📜️script.ts invokes withRootCommandCapacityV1 for the playground, which is an authored resident build retaining a grant. With no inherited grant or service override, the authored script prior is 768 MB; it is admitted by the machine-wide gate, carried in the issued invocation to compiler descendants, and provides a verified parent allowance and growth authority. Root-command tests cover that propagation. Native caller capabilities and retained source-cut authority are issued independently by the root command and remain required.

The component scheduler still uses a jobserver and admission broker with physical share and reserve, host available memory, warden and swap observations. With the verified parent grant it also enforces parent accounting and strict physical handling for primary Wasm finals. Merely removing the outer wrapper therefore does not imply parent allowance is undefined, prevent growth asks, or create headroom. In a hypothetical genuinely absent parent, component-pass does not pass strictFinals=true: strictPhysicalRoom is conditional on strictFinals or parent, although regular available/warden/swap checks and their forced-rescue rules remain.

The running warning is ancestorHolds: it describes a 3,912 MB ask and a 2,048 MB enclosing interactive-service reservation, while reporting a possible 11,060 MB, numerically above that ask. Its suggested 3,912 MB outer grant is not established sufficient for the observed 5,960 MB total. The unwrapped command, only after current owner exits if a retry is needed, is:

    SEMIO_LANGUAGE=en SEMIO_REPO_SEAL=sealed repo ./📜️script.ts dev playground stdio-pdf-1-7 react prototype --source-cut=8f3d53245d10de03ee4280fa7f4a6f5e88d462c7a66e8a05f35a9768676ce11e

It is a new owner that must revalidate retained cut and inputs; capacity and cache reuse remain conditional. No build, process or cache changes were made.
