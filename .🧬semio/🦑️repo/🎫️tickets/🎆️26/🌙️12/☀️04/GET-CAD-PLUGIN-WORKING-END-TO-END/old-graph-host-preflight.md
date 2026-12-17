# Old graph host preflight

At the read-only sample the identified old PID 22362 did not exist and had no open files. This establishes that exact process had exited, but not its earlier in-flight count or the reason for exit. A targeted search under the per-user host cache found no path bearing `h-35228c65c6c5`; the historical run log confirms promotion of seal `e05540f32fac` but not this process's terminal reason.

`repo service host stop --help` exposes no PID or socket selector. The authored all-generations test explicitly says `stop` ends every live generation, so generic stop is not a safe old-only operation while a new host is active. The supersession test describes old hosts draining active loads and retiring once idle. No process or service was stopped in this audit.
