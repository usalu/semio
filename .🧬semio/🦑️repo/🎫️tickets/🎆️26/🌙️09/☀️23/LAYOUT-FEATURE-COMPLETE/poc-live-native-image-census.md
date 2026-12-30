# POC live tool bootstrap and native image census

The worktree detach module imported `./🔬️census/🟦️.ts`, which was missing from the live filesystem and local history. A direct load of the detach module reproduced `ERR_MODULE_NOT_FOUND`. The POC native build continued against its existing pinned source while this issue was inspected.

The restored module uses the repository's existing runtime native port to query Darwin's exact-file `proc_listpidspath` census. A result is accepted only when its byte count fits within the output buffer, preserves complete PID records, and contains only positive process IDs. The existing caller still uses its bounded, independently validated `lsof` census when the native port provides no answer. The older end-to-end `lsof` test now explicitly selects that path so it continues testing the named-process diagnostics. [Darwin libproc interface](https://github.com/apple-oss-distributions/xnu/blob/main/libsyscall/wrappers/libproc/libproc.h)

The runtime module passed seven neutral kernel-response cases and detected an actual read-only descriptor on the host before and after closing it. The live detach module loaded through Node. The actual worktree fleet command imported and ran its read-only status operation through Bun, returning a status report. Both normal and live-requested `repo fleet status --json` also exited successfully without the missing-module warning. No build was restarted and no cache operation was requested.

The owned test runner waited for host capacity. The queued request was cancelled to leave capacity for the POC build. The lightweight fixture and native descriptor checks ran directly against the changed worktree module.
