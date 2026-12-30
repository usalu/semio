# Coarse animal validation

The hedgehog, domestic cat, herring gull and mallard duck all pass the complete catalog validator and the independent Ajv asset schema. Edits to volumes and drawings are confined to the flagged coarse scales; finer representations remain unchanged.

The hedgehog's eyes, plume outlet, pelvis and skeletal markers are generalized at 1:200 and 1:500. The gull's thin wing membranes and feathers are declared as sheets with adequate span, and its coarse outlet and skeletal masses are generalized. The duck's 1:500 web and wing sheets are generalized, its fifth primary starts without a reversed section, and compact outlet and structural marks meet the scale floor. Bilingual decisions explain each scale.

The cat's shared head and foot shapes carry the thermal region associations appropriate to the simplified depiction; compact joint and mass markers are broadened. Thirty rig stress sections are derived from actual elliptical stations in the existing shaft geometry, with one section station normalized per member and six section planes aligned to bone axes. This retains the length of the bones and gives the structural solver section data it did not previously have, so stress-analysis results can change. Fine-scale shaft geometry was not changed.

Validation: full `validateAsset` returns zero findings for all four. The feature test and its Vitest implementation pass, including independent Ajv schema validation and a mathematical check of the cat shaft's area and bending moment. The repository test wrapper was previously blocked by the missing host-capacity import; the existing target Vitest configuration ran directly.
