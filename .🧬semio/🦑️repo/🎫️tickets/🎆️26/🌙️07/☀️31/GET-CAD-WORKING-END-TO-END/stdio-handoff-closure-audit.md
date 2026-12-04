# Stdio CAD Handoff Cross-Check

The original 3-versus-10 hosted-kind failure is superseded by the native descriptor refresh and passing verdict recorded in `stdio-cad-descriptor.md`: a freshly built native component emitted both descriptors, the same linked component passed `descriptor_is_fresh`, and the linked registered-surfaces executable passed all three laws against the installed pair. The present JSON and Pack hashes still match that recorded emission: `582be29f0e0b3c25d9f3650314ace7691751f967672c0f329c0ac06b0df38571` and `eabfc92007c89e80679428e772ea3282b7137ea5f8ae08e612854a10b3c98a2b` respectively.

The current committed roster has exactly `(s.stdio.step, stdio.step, stdio)`, `(s.stdio.dwg, stdio.dwg, stdio)`, and `(s.stdio.dxf, stdio.dxf, stdio)`, alongside 20 app coordinates and three activations. The old descriptor duplicated STEP seven times and DWG twice; hosted rows do not encode standard/subset, which are represented by app dialects. The current source test asserts exact roster equality and one editor and viewer per dialect. This supports stale descriptor as the original cause, rather than a demonstrated loss of seven hosted kinds.

Scope: the passing executable is an earlier linked native artifact, not proof of a newly built shipped stdio Wasm component or all later shared-tree edits. No new build was started.
