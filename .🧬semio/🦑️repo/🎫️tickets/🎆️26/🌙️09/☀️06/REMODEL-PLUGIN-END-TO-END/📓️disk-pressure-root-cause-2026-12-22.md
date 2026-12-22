# Disk pressure root cause, 2026-12-22

## Cause
The fleet cache server `192.168.178.70:6090` is unreachable. The unit uploader (`🗃️unit-cache/🛰️fleet/📤️uploader`) retries each queued unit for up to 24 hours (`maximumJobAgeMilliseconds`) and pins its files in the shared store for that time. The queue held 12,890 failed jobs, whose pin covered 26.78 GiB at the last census. Pinned data is exempt from collection, so the store stayed at about 37 GiB against its 10.75 GiB cap and free disk fell to 7 GiB.

## Done
- Stopped the uploader that this session's React launch had started.
- Moved the queue to `/Volumes/SemioBuild/state/parked-fleet-uploads-2026-12-22`. To resume, move the files back to `/Volumes/SemioBuild/state/b/r/m/u/fl/up`; jobs whose files were collected can no longer be uploaded.
- Released the pin (`🐍️release-upload-pin.ts`) and ran the normal `repo cache cas gc`: 31,982 objects, 30,015.7 MiB freed. Free disk rose from 7 to 37 GB. The oldest local compile results went first, so some later builds may recompile units they would have reused.

## Rule for this machine while the server is unreachable
Launch builds with `SEMIO_UNIT_CACHE_REMOTE=off`.

## Open
The uploader should give up its pin when the server is down and the store is over its cap. Not changed: the running builds use a sealed copy, and this belongs to the fleet work.
