# React Table Payload Reuse

The shared React TableHost memoized parsed columns and rows by the enclosing scene object's identity. In a mounted Testing Library test with 200 rows, replacing the scene object for a selection update while keeping both payload strings identical caused both payloads to be parsed again (one parse became two for each). This is concrete repeated parsing work; it does not establish a measured real-browser latency or the size of any current Sourcing document.

The host now keys each parse by its own encoded payload string. Identical JSON or packed strings reuse the prior decoded result; a changed rows payload is decoded and rendered normally. Selection and sort remain separately read from the current scene. The focused DOM test failed before the change and passed afterward, including a changed-payload replacement verified through Testing Library. One test passed; no browser, service or full build was run. A Three.js duplicate-instance warning appeared during the first test import, without a test failure.

The already held React Sourcing source cut predates this shared renderer change and cannot validate it. A new source cut and corresponding publication/receipts are needed to verify the improvement in the real mounted journey; do not attribute any current running-cut result to this change.
