# Snapshot capture fixture recovery

Authenticated g1-m21 supplied the neutral progress-resume and journal fixtures, restored with exclusive creation after SHA-256 verification. The local test owners evolved since that peer but consume the same fixture fields. Hashes: `a5fc74ab40950cc6e17befb25cf3f37aa65bf97a1a8be306ad59dcc2bc951b2c` and `e9dfbad7fe71840c278f779bd32bb734b1072afc1b55af7c3260cea74712ab54` respectively; acquisition run `20270101T123120360Z-60743-94nnot`.

Focused Bun journal run `20270101T123137548Z-62026-ob9khl`: four pass and one fails because its cancellation assertion expects an unrelated literal first row instead of `JSON.parse(fixture.lines[0])`. The fixture stream assertion immediately before it passes. Integrated capture recovery awaits the missing production capture provider.

The journal cancellation assertion now reads the first row from the neutral fixture; focused run `20270101T123201138Z-63719-4cpwwo` passed all five tests. Integrated recovery run `20270101T123210542Z-64371-7wzdpl` reached all three cases but failed their scratch-owner assertion: the test requires `capture.db` while the provider creates `0.sqlite`. Recovery behavior beyond that assertion remains unverified.
