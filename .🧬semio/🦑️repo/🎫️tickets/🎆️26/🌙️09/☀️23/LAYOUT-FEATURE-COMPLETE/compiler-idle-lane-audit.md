# Compiler idle lane audit

At 20:15 UTC owner plan run 20261226T201559567Z-64836-i388n4 marked exact lane qe834a4 eligible. It contains semio-plugin-describe for snapshot 806dee393b08; pages-release.md records the published descriptor and provenance for that cut. The preserved Layout lane is pe300f3. The mounted image reported 6,134 MiB available of 16,282 MiB. An inode census found 1,474 MiB of allocated files in qe834a4, with all hard links within that lane. A naive upper projection after retirement is 7,608 MiB; shared copy-on-write blocks and concurrent writers may reduce or alter the realized increase.

The authored selected-lane owner is the unit-cache script. Its plan form uses --semio-unit-cache plan --root /Users/ueli/.l/3f08/x/p-16c1dec9/m/u --lane qe834a4; its corresponding gc form substitutes gc for plan and rechecks eligibility. No deletion was performed during this audit.

At 21:06 UTC, q24bc6b (descriptor emitter, source 78e4540ec80f) and pe300f3 (Layout, source 609b2bb29598) both returned eligible from the exact selected-lane dry plan; p6e4059 (Layout, source 78e4540ec80f) returned held. The image had 4,645 MiB free. An inode census found q24bc6b 1,456 MiB, pe300f3 4,287 MiB and p6e4059 3,939 MiB allocated, all observed hard links within their respective lanes. Copy-on-write sharing and activity limit projections. q24bc6b alone was therefore insufficient to reach 7.5 GiB.

Between 21:07:09 and 21:07:28, pe300f3 disappeared and free space rose to 8,969 MiB, already above the prior guest reserve and 7.5 GiB target. This audit performed no deletion; the observed cause is not established. p6e4059 and q24bc6b remained present.
