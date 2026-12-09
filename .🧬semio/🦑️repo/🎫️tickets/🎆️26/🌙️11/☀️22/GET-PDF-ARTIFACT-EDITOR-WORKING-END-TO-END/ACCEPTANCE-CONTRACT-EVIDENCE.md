# Acceptance Contract Evidence

The existing fundamental contract run `20261209T124316555Z-78077-i771vq` passed 313 checks and failed seven. Six failures were editor ownership lookups for HTML, JSON, TXT, XML, CSV and TSV. Their artifact composition files and the committed text-family descriptor identify `stdio-text` as owner; the acceptance matrix still named `stdio`. The matrix now names the actual owner.

The seventh failure was BCF extension disagreement: the artifact definition and format-resolution catalog declare `.bcfzip`, while the matrix used `.bcf`. The selected committed mutation fixture is ZIP data and the independent BCF oracle accepted it in the failing run. The acceptance browser assigns the natural-file name from the matrix extension, so the matrix now uses `.bcfzip`; the mutation fixture remains at its existing path because its own generator and oracle depend on that path.

Verification: `repo tools exec --light bun -- test './✏️s/🔌️plugins/🗄️stdio/🧪️tests/🎯️artifact-acceptance/🧪️contract/🟦️.ts'` (full contract): 320 passed, 0 failed, 989 assertions; run `20261209T124755802Z-84034-kmhpfs`.
