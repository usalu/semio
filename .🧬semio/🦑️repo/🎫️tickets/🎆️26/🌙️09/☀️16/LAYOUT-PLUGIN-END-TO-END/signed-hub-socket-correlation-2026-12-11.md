# Signed Hub Socket Correlation

The signed Package browser witness previously collected Hub frames from all observed sockets in flat arrays and correlated responses solely by numeric request ID. Distinct sockets can reuse an ID, allowing an unrelated response to satisfy a witness. It now retains the exact Playwright WebSocket object on each captured frame and matches upload open, pages and commit, and original open, read and page on the same socket as the corresponding request.

Two neutral cross-socket collision cases passed the new source helper in 20261210T234655450Z-37890-hijvh8 and independently matched SQLite in 20261210T234655455Z-37892-x5fo3j. The modified driver passed syntax checking in 20261210T234655445Z-37891-k5bdce. This is a ticket acceptance change, not product transport verification; no browser, publication or live Hub was run.
