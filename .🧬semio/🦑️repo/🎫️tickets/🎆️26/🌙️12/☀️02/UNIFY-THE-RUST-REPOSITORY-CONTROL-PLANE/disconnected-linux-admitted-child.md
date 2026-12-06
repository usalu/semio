# Disconnected Linux Admitted Child Verification

The cross-compiled aarch64-unknown-linux-musl Rust test executable has SHA-256 ab057f43e5ed7f107d2cfa5c53da93b4321b73bd64b3a5917439dd07fcaaa859. The bounded guest ran Linux 6.18.60-0-virt on ARM64, with one vCPU, 768 MiB guest memory and a real 1,536 MiB host grant. The vfkit connection exposed serial only. Guest init mounted procfs and sysfs, verified that lo was the sole interface, and enabled it before launching the tests. The exact test executable booted from the existing guest image with a single additional deterministic initrd layer. It is a static ARM64 ELF. The virtual machine powered off normally after reporting three Rust tests passed in 0.32 s. The measured guest invocation lasted 0.742 s.

The production lifecycle test ran a real child and granddaughter in three modes. Interrupt returned the interrupt settlement. Preemption returned the preemption settlement. Ordinary child exit returned code 7. Each mode required the exact granddaughter to connect over loopback and publish its own PID. After the lifecycle function returned, the test checked closure of that TCP connection and verified through the kernel that the PID was gone. The separate precedence test also confirmed that preemption survives a later interrupt.

| Exact input or output | SHA-256 |
| --- | --- |
| Maintained Rust test | 3a4f16667e2034e69a31d3a10239d8f18aa2104cb33a703f9aca7c315c9cd1cb |
| Unix lifecycle implementation | ca6024d7d4d612bca745881428f4bbf8a6cdb0c3c069a55912b2bdcd0d633ba3 |
| Kernel | a2cecb9b6fdbd83e87bd43c8040de67300d5b8dde1fc50c34714faa272888f17 |
| Base initramfs | 189402937646965374ef2df5d37f76467135179ae168c88175df2fe3e264a0b0 |
| Boot initrd | f149d91c4634a6793a174a1fd67c260805aec733a9fa668c9a0a072e98681c2f |
| Guest serial | e464f3bd329d9076d5ec6650031d87c3007f3751b5f30195c16fdf632881e27c |

The [guest runner](run-linux-owned-child-guest.py) delegates the locked cross-link to the existing ticket Cargo helper with the pinned Rust compiler and rust-lld. A normal Repo capacity run with 1,536 MiB and one CPU covers the proof. Cargo reuses the shared ticket target. The runner verifies the selected source, toolchain, kernel, base image and linked test image before and after the proof. The full machine receipt is in the ticket generated routes at admitted-child-disconnected-linux.json. No repository product file was changed for this proof.
