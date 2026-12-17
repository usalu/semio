# Public Native Semio Receipt Qualification

[The public qualification driver](action-receipt-public.py) binds an explicitly supplied successful producer, frozen source digest and release receipt digest to the retained frontend and dispatcher. It reuses the repository receipt verifier, checks the frozen source manifest and executable subjects, and refuses live or failed producers. It starts the exact frontend from outside the checkout with an explicit repository root and fresh command context.

The driver reads the real Go prototype action receipt under the mounted Products image and authenticates the existing charge and reserved/committed journal events. The stored action is `@semio-tech/repo-launcher-go:test:prototype` with key `4db45b6bd796865042b04c91cefef21fc9dfa0dd80f8e6db2b31dceeac51040a`. The current charge is 4,293,918,720 bytes. Each native call compares the exact stdout bytes to the authored ordered report. It requires `cache.tasks.native-served` for the matching task, the wrong task with the same key, and the absent all-zero key. The native bound is 15 seconds per query. A timeout, nonzero exit, wrong bytes or missing marker is a qualification failure.

The driver compares two physical snapshots around each command, including both successful and refused outcomes. It fingerprints the entire mounted Products inventory up to 4,096 paths, alongside SHA-256 observations of the charge receipt, journal and exact cached action. It ignores filesystem access time. If any tracked path, byte hash, inode, modification time or change time moves, the command fails qualification. The original signed executable and release metadata are also checked for changes after each call.

```sh
SEMIO_WORKSPACE_ROOT=/Users/ueli/Documents/semio repo tools exec --light --cwd=/Users/ueli/Documents/semio python -- \
  '<ticket>/action-receipt-public.py' --producer '<successful run>' --source '<cut SHA-256>' --receipt '<receipt SHA-256>'
```

The q4 control is pinned to its known producer and digests. Its first shell use from inside the checkout reached the controlled deadline in `20261216T141119222Z-26016-xexpjo`. The outside invocation passed in `20261216T141253851Z-27512-wi1uci` after 13,353.6 milliseconds. It matched the expected Go report bytes with stdout SHA-256 `646f2b73f4449b228ee8e4e39a28332ea39eb594d9aa84a35a0998a460646a50`, and the native marker was absent. The Products charge, journal, action and original action-area fingerprint were unchanged. The final expanded snapshot preflight passed in `20261216T141415310Z-29005-b5a8wz` with 35 physical Products paths. Native execution awaits a signed follow-on release that contains the command.
