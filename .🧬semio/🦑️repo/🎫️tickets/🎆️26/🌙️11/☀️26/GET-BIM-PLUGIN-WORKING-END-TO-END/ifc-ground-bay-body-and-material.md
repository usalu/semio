# Original Ground Bay Body And Material

Private stage `ifc-ground-bay-body`, updates SHA-256 `2e8e6205aa0104f60e331358f7324a79189dcb589cef2545d27c716530b93833`; follow-up `ifc-ground-bay-body-profile-ordinal`, `83a82d04c81e5df22f4e326d68708f4f8fddbf529ab80532bbeff5943d566822`; independent material-receipt stage `ifc-ground-bay-material-receipt`, `7a857bba528e22fd6258a6811a83565c04a8f93df5194eb8e73cec725d3e7be3`. The body requires the separately staged sealed profile ordinal from `ifc-ground-bay-profile-ordinal`.

The typed body uses the original bound Ground wall/storey and canonical depth, reuses the actual original origin and up-direction, and shares the existing paid implementation while keeping Basement ordinal-4 verification distinct. Historical #699 is placement (#488,#2), #700 is extrusion (#698,#2,#522,2.8), and #707 is layer-set usage #277 at 0.185. The existing material test gains the Ground value and wrong-layer refusal.

A complete Ground shape/product is intentionally unavailable: the peer is still implementing the typed Ground contour segments and #702 axis receipt; Basement’s axis verifier has incompatible chronology. No raw ID was substituted. Scratch rustfmt syntax passed; no compilation or runtime test was run.
