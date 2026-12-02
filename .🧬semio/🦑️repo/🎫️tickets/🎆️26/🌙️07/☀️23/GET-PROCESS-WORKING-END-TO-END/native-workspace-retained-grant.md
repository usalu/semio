# Native Workspace Retained-Grant Fallback

Use this only after the actual monolithic workspace run has failed and its terminal log establishes why a staged fallback is needed. The fallback covers the audited stage inventory but does not prove that separate target selections have exactly the monolithic feature resolution. It reads the live workspace rather than the sealed component source; keep sources stable and independently verify that they match the intended final cut for the entire sweep. Its state file does not record source identity.

For a fresh final run on this host, from the repository root, an illustrative invocation is:

```zsh
T=(.🧬semio/🦑️repo/🎫️tickets/🎆*26/🌙*07/☀*23/GET-PROCESS-WORKING-END-TO-END)
T=${T:A}; G=$T/🗑️generated
(
  unset SEMIO_HOST_CAPACITY SEMIO_HOST_CAPACITY_GRANT SEMIO_HOST_CAPACITY_PLAN
  [[ ! -e "$G/native-workspace-final/state.json" ]] || exit 1
  SEMIO_SCHEDULER_DIRECTORY="$G/native-sweep-outer-final" \
    repo capacity run --memory=4096 --cpu=1 -- \
      env SEMIO_SCHEDULER_DIRECTORY="$G/native-sweep-inner-final" \
      python3 "$T/native-workspace-sweep.py" run --memory 4096 --cpu 1 \
      --state "$G/native-workspace-final/state.json"
)
```

The outer and inner single-flight scheduler directories must differ; do not change the host-capacity ledger. The controller propagates the inherited retained grant and ledger to each sequential child while removing only the bypass switch. Each child `repo capacity run` verifies that the inherited retained grant has at least its requested memory and CPU. The repository previously proved retained nesting with an actual 256 MB parent and child in separate scheduler directories. Disk and scheduler checks still occur per stage, and the 4,096 MB grant remains reserved throughout the whole sweep. Retry memory-cancelled stages using the same outer grant pattern and the controller's recorded evidence workflow; pending or skipped stages do not pass automatically. No commands were launched as part of this audit.
