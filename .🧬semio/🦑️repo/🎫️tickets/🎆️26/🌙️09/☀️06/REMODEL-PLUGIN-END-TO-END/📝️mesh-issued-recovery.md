# Mesh issued-resource recovery

- Native test receipt `20270102T010456287Z-59456-02ndrj` failed on the missing `🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/📦️resource/issued.rs`.
- `g1-m18` supplied the authored 5,952-byte file, SHA-256 `9524256fa71765862547c320e11c9099400fa024d2637c71af3c531224363aed`. The restored file has that exact digest. The resource parent matches `g1-m18` at SHA-256 `c371aaa3df6583300ef98896eeb2ba0550a0635dece90a20fe7987232ac6a767`.
- `g1-m14` and `g1-m21` did not have the file. Existing handoff `g1-server-4487` identifies `g1-m18` as its author and also requests its missing tests.
- `repo limits` reports two additional missing test modules: `📦️resource/issued-tests.rs` and `📦️resource/📥️receiving/ifc-wire-tests.rs`. These are outside the requested single-file recovery and have been noted in the existing handoff.
- A targeted `repo cargo --store=shared --configuration=prototype -- check -p semio-ui-scene-mesh --lib` waited for memory and was cancelled before compilation, receipt `20270102T012526235Z-71909-q5t3jc` (exit 130). Its setup reported the framework `Cargo.lock` was made current; it was not manually edited or reverted.
- The full native Model test and release run were not repeated.
