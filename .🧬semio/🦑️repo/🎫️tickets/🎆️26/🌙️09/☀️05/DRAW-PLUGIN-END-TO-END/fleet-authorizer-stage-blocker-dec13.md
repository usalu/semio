# Fleet Authorizer Stage Blocker

The coordinator promoter capture calls `requireNxAuthorizerEntrySitesDeclaredV1(bytes, environment)` and `requireNxAuthorizerWorkerRolesDispatchedV1(bytes, environment)`. The exact coordinator authorizer exports neither. The retired local authorizer contains an entry-sites implementation and capture integration, but its source differs from the coordinator.

The supplemental coordinator capture and the retired local repository library contain no worker-role policy or implementation matching `WorkerRoles`, `workerRoles`, `worker-role`, or `workerRole`; the only captured occurrence is the promoter import and call. The local library has multiple materially different worker dispatch patterns. The missing check’s intended authority and accepted roles cannot be inferred safely from the function name alone. An invented implementation or unconditional export could admit undeclared callers or prevent valid work.

No implementation was staged or published, and no fleet action was taken. A coordinator snapshot containing the actual worker-role policy, dispatcher, scanner and corresponding tests is needed to reconstruct and verify this contract. The entry-sites implementation also requires its exact coordinator scanner and schema dependencies before it can be safely integrated.
