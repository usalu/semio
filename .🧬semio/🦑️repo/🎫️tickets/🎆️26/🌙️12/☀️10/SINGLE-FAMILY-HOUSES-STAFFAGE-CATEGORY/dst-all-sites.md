# Repeated civil hour across all eight sites

On October 29, 2028, the authored Lisbon and Dublin sites repeat 01:00 local time. Brussels, Paris, Amsterdam, Zurich, Vienna and Copenhagen repeat 02:00. Luxon resolves both occurrences as 00:00 and 01:00 UTC in these fixtures. The house solar resolver agreed for all eight sites and returned different solar azimuths for the two instants. The ordinary selection continues to use the earlier instant.

The viewer exposes the choice at an ambiguous hour. Browser test coverage asserts the saved later occurrence and its solar reading after reload. The localized React test also covers the spring gap. The full React conditions file passed all 23 tests, including the two localized repeated-hour and spring-gap cases, in `20261230T084428792Z-90811-r4pw90`. The full browser case still awaits its prerequisites. The native and embed/CLI contracts passed the exact-instant comparison.

Run `20261230T085517449Z-1264-ep417o` exited 0. [Independent site probe](dst-all-sites.ts)
