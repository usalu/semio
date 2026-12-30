# Release browser component producer route

The supported graph producer is `workspace:components`, a `repo:script` target whose command enters the repository-owned components script. For a fresh, current-workspace immutable source cut and an issued release-mode Original, the direct normal route to try after source coherence is:

```sh
SEMIO_MACHINE_STATE_DIRECTORY=/Volumes/SemioBuild/state repo run workspace:components --configuration=release --source=snapshot --output=stream -- describe remodel --profile release --facet browser
```

`repo run --help` documents snapshot execution with the repository issuing the invocation and publishing declared successful outputs. The components entry uses `receiveScriptProcessInvocation`; `ComponentsScript` reads the native caller authority and obtains compiler admission; `describeComponentsV1` checks issued resource control, same caller checkout and matching release profile before building the selected facet. Snapshot source identity accepts the original checkout or its issued snapshot. This is the ordinary producer and does not manufacture an invocation, receipt or retained source. The command passes release mode explicitly because the locally installed native `repo components describe ... --dry-run` currently rendered a plan without `--configuration=release`, while the current source planner inserts that setting for the profile.

For the alternative live-target route, the producer may capture its own source via `--snapshot-sources`; the enclosing `--source=snapshot` route above obtains the snapshot at the repository task boundary. Do not mix a snapshot digest, emitter, or authority from another attempt. The target has declared dependencies and does not use `--exclude-dependencies`.

The fallback runs an intact stored repo door when the live command implementation cannot import; it does not prove that the current task script or its dependency closure can load. The current live missing detach census leaf may therefore still block execution, and the then-missing UI content manifest may block Cargo preparation. A stored door is not proof of a release output from the current source. A graph dry-run of the command was stopped while waiting for host capacity; no graph plan or build was obtained. No component was built in this audit.
