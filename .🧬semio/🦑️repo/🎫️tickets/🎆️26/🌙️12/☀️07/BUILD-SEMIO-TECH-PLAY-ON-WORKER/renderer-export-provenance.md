# Renderer Export Provenance

Read-only audit of current renderer owner exports against origin journals (last 60 segments per origin) and coordinator snapshot 1797043018788-000000-g1-server.

- ShellHost built-node-stores: live d6e06f07d64564c1dc6c20b4e597341952fa69f8fa884f7f5e347c49be00dd8b. Peer m05 segment 75 published bcb66745b3f3103ca326a0c9d10c2c556c33b832ffc750e5683fd1641e9668e8 (13565 bytes) based on live, adding publishWindowBodiesV1 and windowUiHeadsV1. Server segment 1461 subsequently republished d6e06f07 based on bcb66745 in a five-file bulk old-content cohort.
- PluginRuntime turn-settle: live cd785e21d31f95f4ca8d10bbfc5c920e43cd9302a0aea2bb834b2ead268cbdfa. Peer m05 segment 75 published 027cd557825337022163b36b9af9b9bddf48845773e3966e0de9bda3ce3aa4d5 (39410 bytes) based on live, adding PLUGIN_UI_INTAKE_SLICE_MS and createUiIntakeSliceV1. The same server cohort subsequently republished cd785e21 based on 027cd557.
- ShellHost view-state-effects: live c20f99bd2de63ca4dbb5b0f669427385db75453285ace0d8c4e8ffd9f0f7da3e matches coordinator snapshot and lacks notifyProgramToolChange. No replacement was found in the targeted recent owner history.

All names are imported by retained peer-published tests, with no production references found in renderer elements. Existing production functions have related behavior but equivalence to these test contracts is not established. The later server cohort also republished state-shapes, Canvas gumball and surface-bridge; ordering alone does not establish an intentional interface withdrawal.
