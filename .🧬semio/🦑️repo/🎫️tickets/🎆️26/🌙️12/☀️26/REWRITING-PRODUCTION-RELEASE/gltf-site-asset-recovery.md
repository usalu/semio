# glTF site asset recovery

Live preflight `20261228T074957331Z-30284-z2aofk` failed on the missing glTF asset, referenced as both site icon and editor picture. Neither the descriptor nor asset existed in retained cut 3f7b.

Authenticated fleet mesh reads from g1-m01, g1-m02 and g1-m16 returned the same 204-byte asset, SHA-256 `8fa5b42a4a0620e345ae079b2bf3185a94895ee768469080709c0ebddb8fb59a`; g1-m18 reported the asset missing. All four peers returned the same 684-byte site descriptor as live, SHA-256 `cd35f4a2450e615219776cf6e27bcef72063006fc1143162ae9a6a6c5b606356`. Read receipts were `20261228T075039937Z-39045-we7t5w`, `20261228T075043032Z-39962-go1fil`, `20261228T075028434Z-36493-0jyz34`, and `20261228T075035072Z-37908-3atrg5` respectively.

Rechecked the live descriptor digest, verified peer bytes and created the asset exclusively. The live contribution loader and site preflight passed 29 contributions, 17 sites and 40 resolved asset references with zero errors (`20261228T075100893Z-43610-mu5w2l`). No build was run.
