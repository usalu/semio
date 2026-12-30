# Sealed launch fallback

The rewriting release command `20261227T053551054Z-3563-c0z6ke` entered the repository launcher, waited for memory to promote tooling, and fell back to a stored launch partition that lacked its task kernel. The door rejected the selected group before a release build ran.

A fallback launch group must now include the exact kernel selected by the front door. The newest executable stored subset remains eligible if no fully covering coherent group is available. If no stored group carries the entry kernel, the launcher refuses admission before spawning the door. Current-source and readiness commands still require their full kernel set.

The neutral regression failed against the previous selector in `20261227T054209951Z-38063-9bhi90`. The updated selector and existing retention suites passed all 18 cases and 48 assertions in `20261227T054323382Z-57662-ojjghx`. An independent SQLite ranking verifies the fixture expectations. Tooling must still finish promotion on this host before the release command can yield a fresh candidate.
