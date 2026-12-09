# Host crash 2026-12-06 09:31 (semio-g1-m16, 16 GB Mac16,10)

## Evidence
- `/Library/Logs/DiagnosticReports/panic-full-2026-12-06-093105.0002.panic`:
  `userspace watchdog timeout: no successful checkins from WindowServer (2 induced crashes) in 120 seconds`.
- Memory status in the panic report (16 KiB pages):
  - compressorSize 844372 pages, about 12.9 GiB of compressed memory on a 16 GiB host
  - active 1889, inactive 1738, free 3683, wired 160454 (about 2.4 GiB)
  - 268,699,407 compressions and 3,222,637,555 decompressions: severe thrashing
- Prior observations in this session:
  - swap 7.8 to 9.3 GB of 10 GB
  - the warden at `critical`, "compressed memory above its danger line and growing", 17 processes suspended
  - admission still running 5 to 6 grants with negative spare (for example `-3828 MB spare`)
  - the CAD activation graph plan at 7.2 GB plus a 7 GB wasm and a hub cargo unit sharing the host

## Root cause
The memory of all running work far exceeded physical RAM. The kernel compressed it until almost nothing stayed resident. WindowServer could not get pages within 120 s, and the watchdog panicked the machine.

The capacity system did not prevent this:
1. Suspending a process (SIGSTOP) keeps its memory in the compressor and swap, so suspension never relieves this pressure.
2. Admission and the warden did not treat compressed and swapped bytes as consumed memory with a hard ceiling. Once the danger level was reached, nothing was terminated.
3. Interactive system services (WindowServer) had no protected headroom.

## Remedy
Owned by agent "host memory safety"; see `host-memory-safety.md`.
