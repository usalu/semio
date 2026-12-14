# Curved Host Compact Receipt

The baseline curved host loan replays the profile/body and wall product/material every turn. Curved placement then replays the profile/body again. The private `curved-host-compact-receipt` stage captures the full evidence in two separate funded verification turns: one for the curved profile/body and one for the wall product/material. It binds all committed IDs, wall ordinal and graph nonce, checks source read custody on every turn, and only publishes a usable receipt after both checks.

The opt-in `IfcOpeningPlacementHost::CurvedReceipt` reuses that evidence under the same bound source and append-only graph, checking the wall, host placement and upward direction. Its receipt verification charges six work units after the existing bound-read check. The original direct curved verification remains available unchanged.

This is a writer prerequisite only. The existing upper host loan still repeats expensive checks and must be split into capture and source-only lending before it provides a runtime benefit. The individual curved-body verification still needs its existing fixed 648-plus-coefficient-bound work within one turn. A staged Rust unit test checks the graph/wall gate and incomplete receipt; Rustfmt parsing passed. No build or integrated fuel test was run.

Manifest SHA-256 `cc6bba935969fb44f6c4a1dc1f7ff311d1423de630daf9b4a9ba82bbc696cfff`; base inventory `55b1085fd396318721be68d471c6d0e052c56504658aebfe97c897c6e631cec9`.
