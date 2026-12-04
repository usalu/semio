# Result H488: H486 redo (wave 1201)

Finding: H486's fix is NOT lost. Live already holds it: uploader failed branch marks the key settled (markOfferedV1), `dropSpooledJobsV1`/`spooledLocalKeysV1` in fleet/spool-size, retirement sweep (gc/supersession) drops waiting jobs and counts `upload-entry-retired`, `pruneSpillV1` has `keepKeys` (wired in `pruneSpillObjectsV1`), tests present. That is why the H486 stage equalled live.

Remaining gap closed in stage /Users/ueli/semio-wave-sp/1201/H488/stage: the expired-job branch and the root-key-conflict branch ended a job without settling the key, so a later local hit re-offered it. Both now call markOfferedV1. Test: the existing expired-job case also asserts the key is settled. Uploader tests 15 pass (overlay H488/ov). tsc not run (two one-call edits of an in-scope function).
