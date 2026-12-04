# Child output and cancellation

A Node tool wrote 196,608 bytes to each output stream, then exited with code 19 while a descendant held both pipes open for 3.5 seconds. The previous native gate took 3.58 seconds to return. The revised gate returned in 51 ms in a warm run, preserved every byte and propagated exit code 19. The independent Node process returned in 176 ms in the same verification run. Process-to-exit times vary with machine load.

The native stream reader now drains the bytes already in each pipe when the owner exits. A descendant holding a writer can no longer keep the CLI open. The same reader supports recorded Windows runtime launches. During cancellation, the Unix tool supervisor keeps its termination timer active after the tool exits. A descendant that ignored SIGTERM had its TCP connection closed after the configured grace period. Before this fix the connection remained open after the frontend had returned.

The [process reproducer](verify-pipe-drain.py) exercises exact output, exit status and cancellation through the real binary. The existing [tool verification](verify-tools-exec.py) also passed the real C compiler, Node, pseudoterminal and cancellation checks on macOS. Windows and Linux code was cross-checked. A Windows runtime measurement remains open.
