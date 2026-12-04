# Strict Stdio Compiler Image Ownership

The strict registration owner PID 8497, through Repo PIDs 8577 and 16922 and broker 60934, holds a fresh waiting row for 15,139,602,432 bytes in `.cache/b/r/m/u/h`. The prior running row belongs to broker 69166, with the same original reservation and a 1,800,000 ms ramp from `1796328171411`. Its single-flight compiler-image GC watcher PID 78103 is active under the same `.cache/b/r/m/u` root.

The sampled image filesystem had 16,840,089,600 bytes available, with 16,840,945,664 bytes available on the backing host volume. The headroom gate accounts for its floor and the prior writer's remaining linearly decayed reservation; the latter reaches zero at `1796329971411` if that row and ramp remain applicable. A zero estimate does not waive the floor. The solo admission alternative requires no live running row or earlier waiter and a completed reclaim.

The separately owned dry-run `repo cache gc --dry-run --area=rust-tmp,compile-cache-rust --reclaim=3GiB` was already running. Neither that preview nor the ownership observations establish that reclaimable bytes have been freed. No additional scan or cleanup was started.


## Targeted temporary areas

The narrowed Repo cache status completed and identified both candidate areas on the same rust partition. Its recorded zero-byte sizes were several hours old, so a separate bounded read-only census checked the exact directories. `rust-tmp` was empty. `compile-cache-rust` had 584 file entries in the census and about 63.8 MiB allocated, far below the latest roughly 3.3 GiB admission gap. The census measured allocation, not eligibility. No deletion was performed; the existing compiler image collector remains responsible for target, unit and lane reclamation. The previous compiler writer and strict Stdio scheduler jobs were both still live.
