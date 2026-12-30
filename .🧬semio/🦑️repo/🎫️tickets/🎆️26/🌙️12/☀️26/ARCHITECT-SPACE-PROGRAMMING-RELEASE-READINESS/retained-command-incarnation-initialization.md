# Retained command incarnation initialization

The frozen seventh cut omitted the genesis and archive commit witnesses from the direct original emission initializer. Their field descriptions identify incarnations minted by acknowledged commits; the reserved original initializer already starts both as `None`. The direct initializer now does the same. The actual typed-operation publication unit subsequently sets each witness to `Some(incarnation)` upon the corresponding commit.

A focused source check verified the frozen omission, both live initializations and both real publication assignments. No native build was started.
