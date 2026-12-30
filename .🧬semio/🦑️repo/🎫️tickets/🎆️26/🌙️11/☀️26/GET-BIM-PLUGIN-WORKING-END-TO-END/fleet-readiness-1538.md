# Fleet readiness at 15:38

One bounded read-only sample: Linux g1-m04 and Windows g1-m05 remain offline with stale telemetry. The 32 GiB g1-server has zero executing jobs but remains host-busy (77.9% CPU, load 43.81, 14717 MB available).

Fleet workers reports eight ready records overall, but these are not proof of an exact comparable source or available capacity. Among the observed ready records, g1-m02 is host-busy (66% CPU, one queued, 5718 MB available), g1-m07 host telemetry is stale, and g1-m11 is busy with 30 queued, warning memory pressure and no execution headroom. Global why-not-ready returned that the fleet store could not be read. No eligible source-exact native compile target was established; no dispatch or service changes occurred.
