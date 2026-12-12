# Rust image compaction and background upload custody

On local g1-m15, the targeted operator reclaim must be invoked as `repo run repo-cache-reset:cache-reclaim-wait-rust`. I initially added `--exclude-dependencies`, which routed the request through the general source capture and graph planner. I cancelled that own run before target dispatch (exit 130, `20261210T180853466Z-68321-7rwake`). The corrective exact route obtained ordinary command admission and the Rust reclaim operation started.

The exact run `20261210T181023526Z-69452-x3ajie` reached a non-forced detach and returned macOS status 16, `Resource busy`. Its structured receipt reported zero reclaimed bytes. The exact Rust mount remained device 16777263. A native open-file census `20261210T181112605Z-70031-ia4yxb` identified a single open holder on that volume, Bun PID 65837 with one current-directory reference to `.cache/b/r/m/u`. There were no compiler child processes or writable cache-file descriptors attached to that worker.

The process was the detached Cargo unit-cache uploader, with `fleet-upload --root` pointing at the mounted unit cache. It was over 20 hours old, had a fresh authenticated local lease heartbeat, and was outside the build capacity grants. Its sealed source keeps the process alive through a known-down cache outage. The implementation uses the mounted cache root for its process cwd, so even a sleeping uploader blocks a normal image detach.

At 18:14:10 UTC the exact idle process, command, mounted-device identity, open-file census, recent outage marker and uploader lock were rechecked. The queue contained 5,846 durable JSON jobs. With no network or data file open in the uploader, it received SIGTERM (`20261210T181410657Z-72114-3gn8us`). The files and uploader metadata were preserved. PID 65837 exited. The managed spool sidecar immediately started PID 72128, which reopened the same working-directory reference (`20261210T181433643Z-72340-h0gm6c`). Therefore no reclaim retry was issued after checking that the mount had a new holder.

The planned source fix runs the uploader with a working directory on the host while retaining an exact absolute unit-cache root for queue and data access. This keeps the sidecar’s durable resumption model. Persisted outage scheduling and CAS pin retention are a separate problem. No sidecar, Warden or fleet daemon was stopped.

[Earlier cache carry fix](rust-carry-dismantle-1800.md) · [BIM progress](bim-progress-1753.md)

## Live activation at 18:23 UTC

The final uploader source SHA-256 is `43abbc9f57601b7d54261257b0f56479009b9f292453177af0ed5cb650aba53c`. The normal sidecar watcher loaded the new closure and published a current receipt for spool PID 79037. Only after confirming the old sidecar had exited and rechecking the idle uploader and durable queue was SIGTERM sent to its detached old uploader PID 72128 (`20261210T182324199Z-79323-8icgrl`). All 5,846 queue records were still present.

Observation `20261210T182338097Z-79553-3fw7sg` verified the actual replacement uploader PID 79415 used host device 16777230 for its cwd, and the mounted Rust device 16777263 had no open holders. The exact targeted Rust reclaim then started as `20261210T182342363Z-79612-r3he5l`. [Source verification and tests](uploader-host-cwd-1820.md)

The second exact reclaim exited successfully with a settled receipt. Allocated Rust backing bytes decreased from 27,452,014,592 to 18,638,823,424, a difference of 8,813,191,168 bytes. The next Warden sample rated disk soft and reported 30,441,590,784 B free on the host. The registered Stdio watcher recorded its first fully eligible resource sample. The live broker still reports other active admissions, so actual Stdio compilation and browser publication remain pending.
