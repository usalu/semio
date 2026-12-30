# Pending picture window failure

The packed renderer’s `Tce` is `PendingPictureWindowV1`. Its consumer called nonexistent `all` on `createPendingPicturesV1`; the same error was reproduced by mounting the real component (`20261228T195907602Z-72870-91923o`). Both progress consumers now call the existing `visible` method, which selects the exact owner and displayed document. The picture decoder also receives the transfer’s actual current-owner predicate, as required by its existing contract.

The permanent mounted suite passed 3 tests (`20261228T200044985Z-76741-ribqb2`): empty window mount, owner/document isolation, and pending-file decode through the current transfer. The existing domain suite passed 11 tests including Sharp comparison (`20261228T200025869Z-75838-bukp4v`). A rebuilt Play candidate and browser proof are still required.
