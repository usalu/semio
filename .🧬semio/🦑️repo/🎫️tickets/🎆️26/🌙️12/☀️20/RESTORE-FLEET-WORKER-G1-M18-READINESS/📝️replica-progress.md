# Replica Progress

The g1-m18 replica remained connected with synchronization on and its daemon running. Its incoming queue decreased from 42,116 to 41,915 files during observation; the manifest was still unverified. A read-only `repo replica verify --json` was still running when last polled. `repo fleet why-not-ready g1-m18` returned ready, while the detailed worker record continued to show native stage 1/6 and its previous promotion error. The fleet-power and fleet-host sidecars repeatedly exited successfully and restarted with back-off; their purpose and logs require inspection before deciding whether their behavior is faulty.

The repository-gated inspection of fleet launch directories remained queued waiting for memory admission. Existing work was left running and conflict versions were not restored or acknowledged.
