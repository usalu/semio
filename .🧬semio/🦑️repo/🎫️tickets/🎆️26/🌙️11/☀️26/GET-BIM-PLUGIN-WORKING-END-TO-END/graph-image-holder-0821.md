# Graph image holder

At 08:19 UTC, repo lease status (20261227T081937964Z-86254-v9rbuh) showed PID 83168 holding shared native-fixed-image custody for the graph image for 2,422 seconds and the graph snapshot lease. The BIM graph slice PID 79909 was waiting for exclusive custody, blocked by that holder. The holder standing names parent PID 45373 and the other workspace:components session, phase native-journal:body.

The parent corresponds to live run 20261227T072046011Z-45227-pvlnt4, describing energy, stdio-binary and stdio release browser components. Its log at 08:20 still emitted fresh Cargo compiler-artifact and build-script-executed records for real crates; status heartbeats alone were not treated as progress. Repo capacity status (20261227T082106383Z-89966-ceaobu) recorded the parent grant in execution and the child at approximately 978 MB resident and 47.62 CPU seconds.

The evidence supports an active conflicting owner, not a proven leaked lease or deadlock. Letting that authorized owner finish is the supported non-destructive path; no safe forced release was established. No process, lease, image or job was changed.
