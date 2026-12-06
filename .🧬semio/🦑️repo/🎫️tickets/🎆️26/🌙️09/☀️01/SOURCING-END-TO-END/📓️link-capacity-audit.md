# Final Link Capacity Audit

The machine-wide capacity gate decides admission using its current host and grant observations; a granted job remains subject to the enforcing host memory warden. `repo capacity run --help` documents inherited grants, the free-memory floor, pressure, swap, load and other constraints. A 3072 MB reservation is not a measured peak or a guarantee: the reported side-owner grant reached 4435 MB. This peak is for the whole grant and does not establish a final-link peak.

After an actual terminal, inspect `repo capacity status` and use the normal ingress with a conservative explicit reservation via `repo capacity run --memory=<MB> --cpu=1 --jobs=1 -- <normal command>`; choose the memory from a relevant measured peak plus headroom. It may wait and the warden may still intervene. Keep Cargo at `repo cargo --parallelism=1` if one local job is intended. Do not disable capacity admission or lower the estimate merely to start sooner.

The phase-lane schema at `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛤️lanes/🧬️schema/🔣️.json` lines 4–15 describes one concurrent high-memory link/final step, with starvation drain after 120 seconds and alone mode after 600 seconds. This audit did not establish that the current Cargo route invokes it; its presence alone is not proof of enforcement.
