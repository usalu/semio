# Release readiness recheck

- The release run `20261227T090321320Z-39643-oyf3cy` finished failed, exit 1: the pinned partition held no task kernel. This receipt does not establish a successful release artifact.
- The initial installer receipt `20261227T090359555Z-40882-qldfv0` finished failed, exit 75. Its receipt does not identify a successor, so this alone does not establish the final outcome of its retries.
- Fleet test run `20261227T090510331Z-43238-vfu165` finished failed, exit 2.
- The local scheduler status was reachable and reported no running or queued jobs at observation time. This does not establish that fleet admission is available.
- The fleet host view reported `g1-m21` busy and refusing execution: CPU 85%, load 10.02, memory available 2793 MiB, pressure warning, headroom false. The separate readiness query timed out observing the fleet store.
- Repo auth status reported the server not configured (`COMPOSE_SERVER_ADDR`).
- The canonical artifact and the latest installer retry were not established by these read-only queries. No release or installer was launched.
