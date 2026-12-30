# Earlier IFC edition worker request dispatch

The R333 worker accepted an unknown command with the current revision through its fallback export branch. A null message was read before the dispatch error handler and the browser proof did not receive a terminal response. The focused case reproduced the pending request on exact R333 in `20261230T085049644Z-21341-h3832q`.

The proposed worker checks the request envelope before dispatch and routes export only through its explicit command. Unsupported commands return a typed error without changing the open revision. The same worker can export the original IFC bytes after receiving each refused command.

The isolated worker compiled under strict TypeScript in `20261230T085121056Z-22919-8jivhf`. The candidate `531a96df9e2521ec48fa97f2e5f1da2f7295e724fed1b2b1d5718556c66d16e9` passed the malformed request case and six normal IFC4/IFC2X3 worker and UI cases with 62 assertions (`20261230T085136147Z-23869-teptyr`). The transform composes with the proposed earlier IFC4 geometry transport.
