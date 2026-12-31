# Draw release recovery after resume

The previous native, frontend, stage, pinned browser acceptance and promotion receipts all reported terminal `abandoned`. Their candidate manifest was absent. The local Pages checkout still contained preview `7ab3157cb4d5c4a35cec3f868c097baeac0799fe54b4ff452a0ce70caad09c20`.

| Gate | Replacement receipt |
| --- | --- |
| Native Draw component | `20261230T152647370Z-22484-8gl5yg` |
| Release frontend | `20261230T152647381Z-22483-wus7xc` |
| Candidate staging | `20261230T152658052Z-23011-9jqxfg` |
| Pinned browser acceptance | `20261230T152704363Z-23324-s1iify` |
| Pages promotion | `20261230T152714195Z-23694-64bzwx` |

Each replacement receipt was verified running. The staging watcher accepts only these exact producer receipts with successful terminal verdicts. The browser watcher remains pinned to this stage, and promotion remains pinned to this acceptance run. The two staging tests, two browser command tests, four promotion contract tests, and two source provenance tests passed. Neither browser has run against a fresh candidate. The producers are waiting on the capacity ledger and host recovery. 
