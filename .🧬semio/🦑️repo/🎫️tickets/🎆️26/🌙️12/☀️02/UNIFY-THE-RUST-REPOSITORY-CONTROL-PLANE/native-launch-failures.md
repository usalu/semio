# Native process launch ownership

The script runner previously treated an operating-system launch error as an unhandled command when it had no run receipt. The Rust owner now reports the launch error directly in English and German and exits with status 2. A missing interpreter in a private, prepared runtime reproduces the failure at the public entrypoint. A separate direct OS process check verifies that the interpreter is missing. Both the unmodified managed Bun and an isolated warm test executable were exercised.

The public launcher now forwards opaque OS arguments after the script path, including a Unix byte 0xff, an empty argument, and a string resembling a global language option. The independent Python process received the same bytes via the public gate as via direct execution. The pre-change binary instead reported the missing build backend. The Rust test also compiles an unpaired UTF-16 surrogate case for Windows. The x86-64 Windows test executable linked successfully; Windows execution remains open.

The next release candidate selects a single native build owner from the global command prefix. Each owner validates its own flags. On macOS, 10 public commands produced byte-identical output against the preceding optimized binary. The full CLI library suite passed 80 tests. An independent argparse reader matched the initial eight dispatch vectors. The official SDK enumerated 78 tools and completed an asynchronous task.

Verifier scripts are [process launches](📜️verify-workspace-cold.py) and [public command selection](verify-native-owner.py).

The managed installer activated macOS generation `339b6cb94a592edd2fecf8df0c51c1649ebdd07223662b2cc3518b7bb452fb1c`, SHA-256 `9f92151c28d29c52f79b80b1ab80af19c5f7482b432d5689b817f5bde690a4d0`. It also forwards raw script filenames, workspace arguments and child arguments after the build separator. A direct process and the public launcher produced identical bytes for each entry, including options resembling launcher flags. macOS APFS rejects creation of an invalid UTF-8 filename, so that macOS filename check verifies process arguments. Linux created and ran the real raw-named fixture. [Linux evidence](linux-runtime-opaque-arguments.md)

The installed release also returns the localized unknown-runtime and missing-entry diagnostics entirely in Rust. Four public launches matched the independent Go process in English and German. Four workspace-dependent commands now agree when run outside a checkout. [Runtime failures](verify-runtime-refusals.py) · [Checkout discovery](verify-missing-checkout.py)

Cold provisioning now propagates the actual language-selection and cache-location errors in Rust. The verifier compares seven process outcomes with Go and the authored templates. The expanded registry fixture also exercises a missing host distribution through both public binaries.
