# Stage lock online fixture coverage

Test-first parser run `20261229T144236816Z-26000-1aj03u` failed because `--online` was unknown. The parent implemented production handling concurrently. Focused run `20261229T144334529Z-27834-xtt80r` then passed five tests with 55 assertions.

The tests cover opt-in parsing and rejection on non-lock commands, single-stage default offline and explicit online Cargo arguments, the batch combination against both staged inputs in the held overlay, an independently generated Cargo package-set oracle on local-only fixture packages, separate receipt closure and dependencies, unchanged input stages, and no receipt publication when Cargo fails. Actual Cargo updates use the existing scratch fixture without registry dependencies. No remote registry, browser or heavy build was run. Production and help files were not edited by this worker.
