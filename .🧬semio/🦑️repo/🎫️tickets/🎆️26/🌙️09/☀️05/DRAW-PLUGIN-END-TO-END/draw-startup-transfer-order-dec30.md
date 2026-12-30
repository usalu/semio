# Draw first startup transfer order

The retained Pages preview has 42 startup files totaling 41,577,825 published bytes, including a 30,128,596-byte Draw core and a 6,977,733-byte JavaScript bundle. The old manifest order admitted the core alongside three small files and queued the large JavaScript bundle behind them.

First visits now sort the startup downloads by published bytes so the largest required files can start together. The startup page and first worker install both use this ordering. The existing four-transfer concurrency cap, length and digest verification, background refill order and update order are retained. The neutral concurrent fixture first reproduced the prior request order, then passed with the largest files in the first wave and every file verified. The launcher and offline suites passed 66 tests. A controlled release passed inventory and digest-pinned temporary promotion checks. No live startup timing improvement is claimed.

A separate issue in the current shared browser archive sources was reproduced during preview work. The newer application archive path calls custody methods that the store does not yet expose. The schema and helpers are present, but correct write, creation, retirement and blob ownership transitions must agree before the full library and release can be accepted. The ongoing preview regression is scoped independently while that transition is traced.

The official producers remain in host memory admission. The actual Pages checkout remains at the previous preview.
