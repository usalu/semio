# Graph Capacity Audit

The saved doctor snapshot identifies PID 41763 as the holder of a 6,351 MB graph-plan grant, with no published project graph generation. `repo service host status` identifies that PID as the launchd-owned graph service, with one running request and no waiting requests. It reports 53 plans asked and none computed. Doctor says a first whole graph read may take hours on a cold checkout.

The host log showed successive running phases `build:closure-graph`, `build:command-source-imports`, `build:command-source-packages`, then `build:selected-source-inputs`, and subsequent heap censuses changed from 5,521 MB to 5,975 MB. This is evidence of activity, not proof of completion or proof of a stuck request.

`repo service host stop` drains all requests and stops the service; it is not a scoped request cancellation. `repo scheduler cancel <ticket>` cancels scheduler jobs, but no evidence identifies this graph request as such a ticket. No supported scoped cancellation or safe release was established. No process signal, cancellation, service stop or resource-policy change was performed.
