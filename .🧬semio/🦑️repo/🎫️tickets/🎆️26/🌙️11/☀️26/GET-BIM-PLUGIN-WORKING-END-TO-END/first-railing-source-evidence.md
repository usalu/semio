# First Railing Source Evidence

The authored unhosted cellar railing has a four-point path, rectangular posts and top rail, and a panel infill. Warm export excludes the panel from the railing body. The three path segments have 3, 1 and 3 equal divisions, producing eight ordered posts. The body emits posts before the mitred rectangular rail. Its capture has 80 welded points and 124 faces.

`first-railing-verify.mjs` independently reconstructs the post and rail order from the authored snapshot and compares both private captures. It passed for both captures. This validates the fixture-level geometric order; the staged Rust source and weld have not been built or executed.
