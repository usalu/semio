# Wrap long Variation descriptions at the UI text limit

A preview variant can include multiple authored target names. Two names containing 120 four-byte Unicode scalars produce a combined description over the UI text budget even though both names are individually admissible.

The actual preview now groups a long variant into ordered text rows under one stable variant node. It takes the byte capacity from the shared UI text type and splits at a nearby space when available, otherwise at a UTF-8 scalar boundary. All characters remain present across the rows, including values and names for later settings. Short descriptions retain their existing single-node presentation. The authored model and saved journal are unchanged.

The source witness failed on the previous render path in `20270101T161327402Z-64235-g6wa5y`. The current encoder, source, saved-journal and preview checks passed 6 tests and 45 assertions in `20270101T161505226Z-66073-5lbs9k`. Direct native test source admission passed at 104,610 bytes and 1,622 active lines in `20270101T161459304Z-65972-k8f7bi`. The authored native law opens the real window with two long names and checks both locales. That native execution and real browser rendering remain pending. [Independent failure analysis](variation-unicode-label-1610.md)
