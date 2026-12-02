# Borrowed revision traversal in production

The existing synchronous cell and worksheet address paths now append their canonical revision through borrowed XML handles. The traversal holds only a parent stack, with the first 16 entries inline, and resolves a selected child in the same sibling pass that frames its header. The old root rewalk is no longer used for this synchronous address step. Canonical byte framing, sparse XML overlay semantics and the shared-string suffix order are preserved. Fallible overflow allocation returns a revision error before publication.

Ten focused Rust checks and eight independent XML fixtures passed. A depth-300 fixture measured exactly 600 child reads for the new path, compared with more than 45,000 for the rewalking cursor, both when addressing the deepest child and when hashing the root subtree. The sparse overlay comparison matched the independent expected hashes under grants from 1 to 4,096. The inference closure measured 3,618 of 4,000. The incrementally scheduled worksheet path and Store-owned cancellation still need integration.

The previous focused Base native cancellation-control run exited 101 without a surviving diagnostic. The same test has been submitted again with managed fresh-source capture, one compiler slot and retained output. The earlier registered worksheet suite and Hub matrix remain separate.
