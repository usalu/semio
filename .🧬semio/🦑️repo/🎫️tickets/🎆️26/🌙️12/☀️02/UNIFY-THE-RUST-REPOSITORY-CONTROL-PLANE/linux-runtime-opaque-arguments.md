# Opaque script paths and arguments on Linux

The current Rust CLI was built for ARM64 musl and run in the disconnected guest on Linux 6.18.60. It provisioned the authored Bun 1.4.2 distribution from the private guest's fleet fixture, launched a TypeScript file that imported a private workspace package, and reused the same runtime on the next launch without provisioning again.

The neutral `opaque-tail.json` vector supplies the raw bytes `61 ff 62`, an empty argument and `--lang=de`. The guest supplied that tail to both an ordinary TypeScript path and an actual Linux filename containing the same non-UTF-8 byte. A native shell and BusyBox `od` independently encoded every argument as a NUL-delimited byte sequence. The public Rust CLI gave the same output byte for byte as executing the receipt-authorized test runtime directly in both cases.

The neutral `launch-error.json` fixture then pointed the selected warm runtime to a missing interpreter. Direct execution independently returned the kernel's missing-file error. The public CLI returned the declared exit code 2, produced empty stdout and emitted the English and German runtime-start diagnostics. The guest reported the explicit script and cold-runtime success markers and powered off normally. [Guest runner](run-linux-guest.py) · [Guest probe](linux-guest-probe.go)
