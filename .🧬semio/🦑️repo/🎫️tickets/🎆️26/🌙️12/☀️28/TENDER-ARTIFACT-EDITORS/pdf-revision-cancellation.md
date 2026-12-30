# Cancellation during checked PDF Layout revision decoding

The Tender Layout JSON visitor now takes a caller checkpoint before decoding each value, including above nested maps and array items. It still refuses repeated decoded object keys and trailing document data. Direct Layout reads use the same visitor. The trusted-source PDF boundary reuses the checked reader and observes checkpoints before and after embedded Tender and edited Layout validation. Refusal returns no revised Tender.

The neutral regression now includes cancellation at checkpoint 100, inside a nested Layout attachment. The independent Python decoder counted 5,063 values in the retained generated Layout fixture `20261229T160047866Z-20238-xoc37w`, which confirms this checkpoint is inside the visitor's work. The native revision fixture run `20261229T155732611Z-13878-zygvpp` and isolated Rust source-harness run `20261229T160113026Z-21123-swul8z` were queued at review. The previous 31-pass Rust run predates this edit. The visitor is cooperative cancellation inside one bounded parse. Native scheduling still needs the PDF owner to retain source identity and yield across its controlled stages.

The accompanying PDF work now proves raw stream identity only after structural name-tree completion, strict decoded-name uniqueness, and a matching FileSpec. The borrowed implementation's twelve isolated tests include a later malformed key and a second UTF-16BE alias, either of which invalidates an earlier candidate. Cross-name stream identity, decoded byte linkage and retained file-action ownership are still being addressed. See [the PDF attachment proof](pdf-attachment-proof.md) and [the reusable JSON receiver trace](pdf-retained-json-seam.md).

At review, graph-cache recovery `20261229T155105831Z-485-wy6nfz` was still running and descriptor generation `20261229T153205552Z-66118-to8wl4` was held at graph planning. There is no verified integrated build for the GitHub Pages checkout.

The repository source-limit gate passed all three touched Rust files. Both Rust test commands are still awaiting capacity.
