# Data Volume Capacity Sample

At 00:25:14 UTC, managed light run 20261213T002514111Z-71974-q69juc reported 2,517,120 KiB available on /System/Volumes/Data and 99% used. Process metadata showed fseventsd PID 29553 at 2,804,176 KiB RSS, retained PID 1603 at 33,424 KiB RSS, and no cargo or rustc process in the selected sample. A native fleet repo child PID 69647 was present, but this metadata does not establish that it wrote disk or caused the loss. Enumeration of /private/var/vm returned no visible entries, so the drop cannot be assigned to swap or a particular file from these samples. No process or data was changed; no safe reclaim candidate was established.


At 00:47:41 UTC run 20261213T004741147Z-90951-svzf7f reported 5,398,160 KiB Data free, swap 29,520.81 MiB used of 30,208 MiB, and PID 1603 alive with parent 1596 and RSS 25,936 KiB. Direct store read 20261213T004805035Z-91392-lgf242 confirmed g1-m15 retired by g1-server for stale-base-write, marker mtime 2026-12-12 02:10:36 UTC. Its 23:25:31 UTC origin head is not a recovery receipt. Retained evidence does not establish a newer verified coordinator handoff; no fresh authenticated coordinator or fleet query was made.
