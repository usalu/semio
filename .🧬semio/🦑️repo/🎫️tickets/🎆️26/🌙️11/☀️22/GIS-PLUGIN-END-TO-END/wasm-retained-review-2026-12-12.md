# WASM Retained Scope Review

The reviewed live change keeps the retained source witness through package consumption and closes it in the outer cleanup on success, lane pressure, proof refusal and exceptions. Pool and compiler capacity still release inside the writer before consumption; the Cargo build lease remains held until after the witness closes. The successful result carries its own retained witness into the callback after the lane-pressure and proof branches. No blocking lifecycle or type-flow defect was identified by inspection.

On the default path without deferred edits, `prove` does not select source blobs, so `recheckDeferred` checks control and traverses an empty selection. For a deferred path, `prove` selects the matching retained body once through `witness.input`; the package recheck then verifies those selected physical blobs. This verifies retained deferred bodies, not current live source bytes or edits outside the watcher interval.

`stageRepositoryArtifacts` accepts only `immutable` and `timeoutMs` publication options. It delegates the staging and commit to `stageOwnedArtifactsV1` without exposing a caller-provided validation hook immediately before atomic commit. A later package recheck failure cannot roll back a generation already published by that API. No builds were run in this review.
