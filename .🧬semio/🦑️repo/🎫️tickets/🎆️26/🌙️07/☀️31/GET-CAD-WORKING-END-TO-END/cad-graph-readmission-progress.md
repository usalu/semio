# Graph readmission progress

Dev CAD worker 83546 reached 139,035 inventory observations and 46 owner checks, then exceeded its effective 1,536 MB reservation at 2,174 MB. The existing host 58851 retired that worker and admitted replacement 12909 at 3,079 MB. The launcher continued, and the replacement independently resumed scanning. It later reported 100,522 observations and two restored owner checkpoints. These numbers characterize the replacement attempt and are not additive with the earlier one. Port 6020 remained closed.

The service intentionally keeps decision notices in later progress frames for five minutes. Its bilingual readmission notice described the worker as still waiting for a larger reservation even though a replacement was already running under a confirmed grant. The catalog now reports the historical request accurately. Live waiting is still conveyed by the separate capacity progress frame. The grant-growth law failed for the old text and the full suite passed after the change, with 13 tests and 75 assertions. This is a local reporting fix; it did not alter admission, stop a worker, or verify deployment on host 58851.

The authenticated Hub retry still awaits this same host generation. Neither its Vitest test nor the browser result has been observed.
