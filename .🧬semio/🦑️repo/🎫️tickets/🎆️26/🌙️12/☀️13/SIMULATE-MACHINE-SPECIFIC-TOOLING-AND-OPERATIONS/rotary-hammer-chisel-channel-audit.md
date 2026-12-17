# Rotary Hammer Chisel Channel

The shipped `rotaryHammer.chiselChannel` already declares width 30 mm, length 300 mm and depth 30 mm. The neutral model retains those values and describes a vertical flat chisel with a 30 mm cutting edge, an 8 mm thick wedge, a 40 mm wedge height and an 18 mm diameter shank. The shank shoulder must stay outside the stock through the full stroke. The supported slab and dust extraction are explicit author attestations; the collision bounds cover blade, shank, guard and body.

The ideal calibrated channel has a level floor and square retained end walls. Overlapping 8 mm footprints at 6 mm pitch produce 50 stations. Six layers of at most 5 mm produce 300 vertical air-to-contact strokes; the tool returns to air before lateral repositioning. The expected nominal removed volume is 0.00027 m³. This is a declared idealized removal calibration for brittle concrete, not a prediction that an arbitrary physical impact produces a smooth rectangular cavity.

The language-neutral fixture has 26 cases. The tiny native Rust test and independent Three.js test pass, including translated stock, wedge mesh signed volume, coverage, axis, depth, edge, shoulder, support, extraction and collision checks. Native BRep and retained application tests have not run.

Typed wire, records, catalogue, Flow, semantic and SQLite stages reserve tags 62/65 and tables 151/152 after Face Mill. `compose-rotary-hammer-chisel-channel-contract-check.mjs` checks the typed contract against the Spray predecessor; `compose-rotary-hammer-chisel-channel-archive.mjs` composes over the complete Face Mill archive and passes a physical SQLite round-trip with 194 assertions. No candidate is mounted.


## Editor staging

`compose-rotary-hammer-chisel-editor.mjs` layers the typed direct command, retained pointer route and closed grouped fixture on the Chisel replay. The fixture binds the selected concrete member revision, cursor, installed tool settings, machine and capability; both support and extraction attestations are required. The picker derives the end from the installed channel length. Invalid re-arming clears the previous fixture.

The preview renders both wedge-end profiles, the shank, guard and body sweeps, the platform, retained channel end walls and each actual air-to-contact stroke. The App acceptance law is a separate Cargo test target with an explicit broad-workshop dispatch. Guarded composition, rustfmt and AJV closed-schema/identity checks pass. Native App execution, source closure admission and the real BRep gate are still pending.

The full Face Mill and Chisel UI candidate currently exceeds editor and Workshop authored-source limits; the separate Chisel App target alone does not solve all shared-source growth. Additional owner splits are staged by the parallel owner before any mount. The App law covers a wrong-machine re-arm in addition to independent support/extraction and revision refusals.

The final editor overlay also adds every currently missing typed measure to the closed pane-smoke match; 14 missing variants were identified in the cumulative candidate. The same guard retains all existing explicit branches.
