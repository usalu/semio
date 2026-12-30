# Editor input ownership

The held-controls and keyboard-chords consumers required two missing editor-input exports. The live owner matched g1-server/m14/m16, which lacked those exports. g1-m06 held an additive version with the remaining live source intact (SHA-256 f870013977ffe6bd99de4964f25fe9f761b8f88b2cdffc2c4b820800c1daebdc); the two functions and selector were restored as that exact hunk. Held input retains its nearest window, panel, dialog or shell identity; interactive controls retain ordinary keys. The neutral held-controls fixture was missing and restored create-only from g1-m06, SHA-256 a7fdfa468d3d34052b5ffa85bcdc86aa9c49e111bc55eccc1340bcbfe7860316.

The BIM React entry linked 2,296 modules without problems (20261227T064953129Z-79645-kw92ke). Held-controls passed 17 tests (20261227T065035574Z-80774-xe70ty). Four neutral control cases also passed with Testing Library role queries as an independent accessibility oracle (20261227T065124650Z-82343-97cm65).
