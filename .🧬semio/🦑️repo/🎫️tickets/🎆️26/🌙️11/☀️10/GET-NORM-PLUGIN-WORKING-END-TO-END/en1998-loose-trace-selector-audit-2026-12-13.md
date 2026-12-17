# EN 1998 loose trace selector source census

Read-only source census: each row lists leading-dot alternatives and literal EN1998 ID templates containing any one alternative. The current matcher ORs substrings; entries listed here are candidates, not a normative mapping. Runtime-generated or concatenated IDs may be absent from this lexical census. Exact prefix plus segment-aware suffix or a typed structured matcher is needed; IDs can themselves contain dots.


## SEI-01
Selectors: `.groundClass`, `.profile.siteResponse`.
- `en1998.5.{}.profile.siteResponse` — `🧬️schema/💡️inferences/🌊️geotechnical-details/🦀️.rs:332`
- `en1998.site.groundClass` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧩️building-details/🦀️.rs:24`

## SEI-02
Selectors: `.zone0`.
- `en1998.1.{bid}.zone0` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🦀️.rs:131`

## SEI-06
Selectors: `.timeHistory.`.
- `en1998.1.{bid}.timeHistory.record.{}` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🪧️horizontal-elements/🦀️.rs:202`
- `en1998.1.{bid}.timeHistory.records` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🪧️horizontal-elements/🦀️.rs:238`
- `en1998.1.{bid}.timeHistory.zeroPeriod` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🪧️horizontal-elements/🦀️.rs:280`
- `en1998.1.{bid}.timeHistory.spectrum` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🪧️horizontal-elements/🦀️.rs:298`

## SEI-10
Selectors: `.importance`.
- `en1998.1.{bid}.importance` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧩️building-details/🦀️.rs:62`

## SEI-11
Selectors: `.baseShear`.
- `en1998.1.{bid}.{}.baseShear` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🧭️direction-and-base-shear/🦀️.rs:103`

## SEI-20
Selectors: `.regularity.claim`, `.regularity.derived`, `.planDims`, `.elevationRegularity.`, `.planRegularity`.
- `en1998.1.{bid}.regularity.derived` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧩️building-details/🦀️.rs:124`
- `en1998.1.{bid}.regularity.claim` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🏢️building-regularity-and-base-shear-checks/🦀️.rs:106`
- `en1998.1.{bid}.storey.{}.planRegularity` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🏢️building-regularity-and-base-shear-checks/🦀️.rs:167`
- `en1998.1.{bid}.elevationRegularity.{}-{}` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🏢️building-regularity-and-base-shear-checks/🦀️.rs:205`
- `en1998.1.{bid}.planDims` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🏢️building-regularity-and-base-shear-checks/🦀️.rs:237`

## SEI-30
Selectors: `.qLimit`, `.qDetail`, `.system.na`, `.multipleSystems`.
- `en1998.1.{bid}.system.na` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🦀️.rs:143`
- `en1998.1.{bid}.multipleSystems` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🏢️building-regularity-and-base-shear-checks/🦀️.rs:276`
- `en1998.1.{bid}.{}.member.{}.qDetail` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🔗️ductility-and-masonry/🦀️.rs:249`
- `en1998.1.{bid}.{}.qLimit` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🧭️direction-and-base-shear/🦀️.rs:74`

## SEI-35
Selectors: `.t1Given`, `.t1Rayleigh`.
- `en1998.1.{bid}.t1Rayleigh` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🏢️building-regularity-and-base-shear-checks/🦀️.rs:29`
- `en1998.1.{bid}.t1Given` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🏢️building-regularity-and-base-shear-checks/🦀️.rs:60`

## SEI-40
Selectors: `.lfm`.
- `en1998.1.{bid}.lfm` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🏢️building-regularity-and-base-shear-checks/🦀️.rs:309`

## SEI-41
Selectors: `.torsion`.
- `en1998.1.{bid}.{}.torsion` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🏬️storey-forces-and-drift/🦀️.rs:32`

## SEI-43
Selectors: `.direction`.
- `en1998.1.{bid}.{}.direction` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🧭️direction-and-base-shear/🦀️.rs:23`

## SEI-44
Selectors: `.pdelta.`.
- `en1998.1.{bid}.{}.pdelta.{}` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🏬️storey-forces-and-drift/🦀️.rs:152`

## SEI-45
Selectors: `.drift.`.
- `en1998.1.{bid}.{}.drift.{}` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🏬️storey-forces-and-drift/🦀️.rs:127`

## SEI-46
Selectors: `.baseShear`, `.storeyForces`, `.ductility`, `.componentCombination`, `.overturning`.
- `en1998.6.{}.overturning` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:662`
- `en1998.1.{bid}.{}.componentCombination` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🦀️.rs:71`
- `en1998.1.{bid}.{}.ductility` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🔗️ductility-and-masonry/🦀️.rs:346`
- `en1998.1.{bid}.{}.storeyForces.{}` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🏬️storey-forces-and-drift/🦀️.rs:78`
- `en1998.1.{bid}.{}.baseShear` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🧭️direction-and-base-shear/🦀️.rs:103`
- `en1998.1.{bid}.{}.overturning` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🪧️horizontal-elements/🦀️.rs:138`

## SEI-47
Selectors: `.joint.gap`.
- `en1998.1.{bid}.joint.gap` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧩️building-details/🦀️.rs:148`

## SEI-48
Selectors: `.diaphragm`.
- `en1998.1.{bid}.{}.diaphragm` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🔗️ductility-and-masonry/🦀️.rs:363`
- `en1998.1.{bid}.{}.diaphragm.{}.shear` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🪧️horizontal-elements/🦀️.rs:35`
- `en1998.1.{bid}.{}.diaphragm.{}.chord` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🪧️horizontal-elements/🦀️.rs:84`

## SEI-49
Selectors: `.nonstructural.force`.
- `en1998.1.{bid}.nonstructural.force` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧩️building-details/🦀️.rs:167`

## SEI-50
Selectors: `.capacityDesign.nodes`, `.rc.`, `.region.`.
- `en1998.1.{bid}.capacityDesign.nodes` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧩️building-details/🦀️.rs:190`
- `en1998.1.{bid}.region.{}.{name}` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🔩️critical-regions/🦀️.rs:41`
- `en1998.1.{bid}.{}.member.{}.rc.minB` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🔗️ductility-and-masonry/🦀️.rs:24`
- `en1998.1.{bid}.{}.member.{}.rc.rhoPrimeAbs` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🔗️ductility-and-masonry/🦀️.rs:46`
- `en1998.1.{bid}.{}.member.{}.rc.beamMinB` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🔗️ductility-and-masonry/🦀️.rs:72`
- `en1998.1.{bid}.{}.member.{}.rc.rho` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🔗️ductility-and-masonry/🦀️.rs:97`
- `en1998.1.{bid}.{}.member.{}.rc.noSteelClass` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🔗️ductility-and-masonry/🦀️.rs:128`
- `en1998.1.{bid}.{}.member.{}.rc.omegaWd` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🔗️ductility-and-masonry/🦀️.rs:155`
- `en1998.1.{bid}.{}.member.{}.rc.rhoPrime` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🔗️ductility-and-masonry/🦀️.rs:178`
- `en1998.1.{bid}.{}.member.{}.rc.omegaWdBeam` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🔗️ductility-and-masonry/🦀️.rs:200`

## SEI-51
Selectors: `.capacityDesign.nodes`, `.steel.class`.
- `en1998.1.{bid}.capacityDesign.nodes` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧩️building-details/🦀️.rs:190`
- `en1998.1.{bid}.{}.member.{}.steel.class` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🔗️ductility-and-masonry/🦀️.rs:227`

## SEI-52
Selectors: `.timberConnection`, `.masonryWall`, `.masonry.simple`.
- `en1998.1.{bid}.member.{}.timberConnection` — `🧬️schema/💡️inferences/🪨️part-details/🦀️.rs:223`
- `en1998.1.{bid}.member.{}.masonryWall` — `🧬️schema/💡️inferences/🪨️part-details/🦀️.rs:240`
- `en1998.1.{bid}.{}.masonry.simple` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🔗️ductility-and-masonry/🦀️.rs:295`

## GE-01
Selectors: `.profile.siteResponse`, `.profile.shearModulus`.
- `en1998.5.{}.profile.shearModulus` — `🧬️schema/💡️inferences/🫧️liquefaction-checks/🦀️.rs:196`
- `en1998.5.{}.profile.siteResponse` — `🧬️schema/💡️inferences/🌊️geotechnical-details/🦀️.rs:332`

## GE-02
Selectors: `.liquefaction.screen`.
- `en1998.5.{}.liquefaction.screen` — `🧬️schema/💡️inferences/🌊️geotechnical-details/🦀️.rs:106`

## GE-03
Selectors: `.liquefaction`, `.layer.`.
- `en1998.5.{}.layer.{}.poreRatio` — `🧬️schema/💡️inferences/🫧️liquefaction-checks/🦀️.rs:42`
- `en1998.5.{}.liquefaction` — `🧬️schema/💡️inferences/🌊️geotechnical-details/🦀️.rs:49`
- `en1998.5.{}.liquefaction.youd` — `🧬️schema/💡️inferences/🌊️geotechnical-details/🦀️.rs:93`
- `en1998.5.{}.liquefaction.screen` — `🧬️schema/💡️inferences/🌊️geotechnical-details/🦀️.rs:106`
- `en1998.5.{}.layer.{}.liquefaction` — `🧬️schema/💡️inferences/🌊️geotechnical-details/🦀️.rs:258`
- `en1998.5.{}.profile.liquefaction` — `🧬️schema/💡️inferences/🌊️geotechnical-details/🦀️.rs:309`

## GE-04
Selectors: `.poreRatio`, `.spreading`.
- `en1998.5.{}.layer.{}.poreRatio` — `🧬️schema/💡️inferences/🫧️liquefaction-checks/🦀️.rs:42`
- `en1998.5.{}.spreading` — `🧬️schema/💡️inferences/🫧️liquefaction-checks/🦀️.rs:68`

## GE-05
Selectors: `.slope`.
- `en1998.5.slope.na` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:529`
- `en1998.5.{}.slope` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:616`
- `en1998.5.{}.slope` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:626`
- `en1998.5.{}.slope` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:631`
- `en1998.5.slope.na` — `🧬️schema/💡️inferences/🧮️units/🦀️.rs:28`

## GE-06
Selectors: `.annexF`.
- `en1998.5.{}.annexF` — `🧬️schema/💡️inferences/🌊️geotechnical-details/🦀️.rs:130`

## GE-07
Selectors: `.sliding`.
- `en1998.5.{}.sliding` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:482`

## GE-08
Selectors: `.tie`, `.displacement`.
- `en1998.5.tie-beam.na` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:523`
- `en1998.5.{}.tie` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:583`
- `en1998.5.{}.tie` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:588`
- `en1998.5.{}.displacement` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:599`
- `en1998.5.tie-beam.na` — `🧬️schema/💡️inferences/🧮️units/🦀️.rs:28`

## GE-09
Selectors: `.radiationDamping`.
- `en1998.5.{}.radiationDamping` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:497`

## GE-10
Selectors: `.thrust`.
- `en1998.5.{}.thrust` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:691`
- `en1998.5.{}.thrust` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:698`

## GE-11
Selectors: `.water`.
- `en1998.5.{}.water` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:708`

## GE-12
Selectors: `.pile.inertial`, `.pile.kinematic`, `.pile.moment`, `.pile.length`, `.pile.liquefiedBuckling`, `.pile.liquefiedMoment`.
- `en1998.5.{}.pile.liquefiedBuckling` — `🧬️schema/💡️inferences/🫧️liquefaction-checks/🦀️.rs:133`
- `en1998.5.{}.pile.liquefiedMoment` — `🧬️schema/💡️inferences/🫧️liquefaction-checks/🦀️.rs:160`
- `en1998.5.{}.pile.length` — `🧬️schema/💡️inferences/🌊️geotechnical-details/🦀️.rs:171`
- `en1998.5.{}.pile.inertial` — `🧬️schema/💡️inferences/🌊️geotechnical-details/🦀️.rs:180`
- `en1998.5.{}.pile.kinematic` — `🧬️schema/💡️inferences/🌊️geotechnical-details/🦀️.rs:199`
- `en1998.5.{}.pile.moment` — `🧬️schema/💡️inferences/🌊️geotechnical-details/🦀️.rs:211`
- `en1998.5.{}.pile.kinematic` — `🧬️schema/💡️inferences/🌊️geotechnical-details/🦀️.rs:221`

## BR-01
Selectors: `.action.importance`.
No complete literal ID template found in this scan; inspect dynamically constructed producers before changing.

## BR-03
Selectors: `.pier.`, `.behaviour`.
- `en1998.2.{}.pier.shear` — `🧬️schema/💡️inferences/🪨️part-details/🦀️.rs:201`

## BR-04
Selectors: `.analysis.massParticipation`.
No complete literal ID template found in this scan; inspect dynamically constructed producers before changing.

## BR-05
Selectors: `.action.stiffness`.
No complete literal ID template found in this scan; inspect dynamically constructed producers before changing.

## BR-06
Selectors: `.pier.`, `.combination`.
- `en1998.2.{}.pier.shear` — `🧬️schema/💡️inferences/🪨️part-details/🦀️.rs:201`

## BR-07
Selectors: `.pier.`, `.flexure`.
- `en1998.2.{}.pier.shear` — `🧬️schema/💡️inferences/🪨️part-details/🦀️.rs:201`

## BR-08
Selectors: `.pier.`, `.shear`.
- `en1998.2.{}.shear` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:226`
- `en1998.4.{}.shear` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:392`
- `en1998.5.{}.profile.shearModulus` — `🧬️schema/💡️inferences/🫧️liquefaction-checks/🦀️.rs:196`
- `en1998.2.{}.pier.shear` — `🧬️schema/💡️inferences/🪨️part-details/🦀️.rs:201`
- `en1998.1.{bid}.{}.diaphragm.{}.shear` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🪧️horizontal-elements/🦀️.rs:35`

## BR-09
Selectors: `.displacement`, `.seat`.
- `en1998.5.{}.displacement` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:599`

## BR-11
Selectors: `.base.`.
No complete literal ID template found in this scan; inspect dynamically constructed producers before changing.

## AS-01
Selectors: `.analysisMethod`, `.capacity`.
- `en1998.3.{}.capacity` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:332`
- `en1998.3.{}.analysisMethod` — `🧬️schema/💡️inferences/🏚️assessment-checks/🦀️.rs:100`
- `en1998.1.{bid}.capacityDesign.nodes` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧩️building-details/🦀️.rs:190`
- `en1998.1.{bid}.capacityDesign.joint.{jid}` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧩️building-details/🦀️.rs:214`

## AS-02
Selectors: `.limitState`, `.capacity`.
- `en1998.3.{}.capacity` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:332`
- `en1998.3.{}.limitState` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:337`
- `en1998.1.{bid}.capacityDesign.nodes` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧩️building-details/🦀️.rs:190`
- `en1998.1.{bid}.capacityDesign.joint.{jid}` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧩️building-details/🦀️.rs:214`

## AS-03
Selectors: `.chordRotation.derivation`, `.cyclicShear`.
- `en1998.3.{}.cyclicShear` — `🧬️schema/💡️inferences/🏚️assessment-checks/🦀️.rs:32`
- `en1998.3.{}.chordRotation.derivation` — `🧬️schema/💡️inferences/🪨️part-details/🦀️.rs:151`

## AS-04
Selectors: `.chordRotation.derivation`.
- `en1998.3.{}.chordRotation.derivation` — `🧬️schema/💡️inferences/🪨️part-details/🦀️.rs:151`

## AS-05
Selectors: `.chordRotation.derivation`, `.chordRotation`.
- `en1998.3.{}.chordRotation` — `🧬️schema/💡️inferences/🪨️part-details/🦀️.rs:73`
- `en1998.3.{}.chordRotation.derivation` — `🧬️schema/💡️inferences/🪨️part-details/🦀️.rs:151`
- `en1998.3.{}.chordRotation.linearity` — `🧬️schema/💡️inferences/🪨️part-details/🦀️.rs:161`
- `en1998.3.{}.chordRotation.core` — `🧬️schema/💡️inferences/🪨️part-details/🦀️.rs:178`

## AS-06
Selectors: `.cyclicShear`.
- `en1998.3.{}.cyclicShear` — `🧬️schema/💡️inferences/🏚️assessment-checks/🦀️.rs:32`

## AS-07
Selectors: `.chordRotation`, `.cyclicShear`.
- `en1998.3.{}.cyclicShear` — `🧬️schema/💡️inferences/🏚️assessment-checks/🦀️.rs:32`
- `en1998.3.{}.chordRotation` — `🧬️schema/💡️inferences/🪨️part-details/🦀️.rs:73`
- `en1998.3.{}.chordRotation.derivation` — `🧬️schema/💡️inferences/🪨️part-details/🦀️.rs:151`
- `en1998.3.{}.chordRotation.linearity` — `🧬️schema/💡️inferences/🪨️part-details/🦀️.rs:161`
- `en1998.3.{}.chordRotation.core` — `🧬️schema/💡️inferences/🪨️part-details/🦀️.rs:178`

## AS-08
Selectors: `.analysisMethod`.
- `en1998.3.{}.analysisMethod` — `🧬️schema/💡️inferences/🏚️assessment-checks/🦀️.rs:100`

## AS-10
Selectors: `.limitState`, `.capacity`.
- `en1998.3.{}.capacity` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:332`
- `en1998.3.{}.limitState` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:337`
- `en1998.1.{bid}.capacityDesign.nodes` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧩️building-details/🦀️.rs:190`
- `en1998.1.{bid}.capacityDesign.joint.{jid}` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧩️building-details/🦀️.rs:214`

## ST-01
Selectors: `.wall`, `.anchor`.
- `en1998.4.{}.wall` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:363`
- `en1998.4.{}.anchor` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:371`
- `en1998.5.wall.na` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:517`
- `en1998.5.wall.na` — `🧬️schema/💡️inferences/🧮️units/🦀️.rs:28`

## ST-02
Selectors: `.pressure`, `.slosh`.
No complete literal ID template found in this scan; inspect dynamically constructed producers before changing.

## TW-02
Selectors: `.period`.
- `en1998.2.{}.periodRatio` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:199`
- `en1998.6.{}.period` — `🧬️schema/💡️inferences/🪨️part-details/🦀️.rs:25`

## TW-03
Selectors: `.modal.massParticipation`, `.modal.overturning`.
No complete literal ID template found in this scan; inspect dynamically constructed producers before changing.

## TW-04
Selectors: `.overturning`, `.interaction`, `.period`.
- `en1998.2.{}.periodRatio` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:199`
- `en1998.6.{}.overturning` — `🧬️schema/💡️inferences/⚖️part-evaluators/🦀️.rs:662`
- `en1998.6.{}.period` — `🧬️schema/💡️inferences/🪨️part-details/🦀️.rs:25`
- `en1998.1.{bid}.{}.overturning` — `🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🪧️horizontal-elements/🦀️.rs:138`

## Confirmed unrelated matches

- AS-01, AS-02 and AS-10 `.capacity` also match Part 1 capacityDesign node/joint results. Intended Part 3 assessment capacity requires `en1998.3.` with terminal `.capacity` and an actual assessment subject.
- TW-02/TW-04 `.period` also match Part 2 `.periodRatio`; TW-04 `.overturning` also matches Part 1 building overturning. Require tower Part 6 prefix and exact terminal segment where producer permits.
- SEI-46 `.overturning` also matches Part 6 tower overturning. ST-01 `.wall` matches Part 5 `wall.na`. BR-09 `.displacement` matches Part 5 foundation displacement.
- BR-03/06/07/08 use OR over `.pier.` and a second intended type; the Part 2 pier shear result is consequently included in all four. Matching must express conjunction when that is the intended relationship, not merely add a Part 2 prefix.

Report renderer and source proof are recorded in `norm-overview-cross-link-audit-2026-12-13.md`. No product edits or mounted browser assertions were made.


## Confirmed bridge and tower dynamic IDs

Under EN1998 `🧬️schema/🌉️structure-checks/🌉️bridge-action/🦀️.rs`, BR-03 emits `en1998.2.{bridge.id}.pier.{pier.id}.behaviour` (line 77) and BR-06 emits `en1998.2.{bridge.id}.pier.{pier.id}.combination` (line 100). `🌉️bridge-spectrum/🦀️.rs` emits BR-07 flexure and shear as `en1998.2.{bridge.id}.pier.{pier.id}.flexure` and `.shear` (lines 88, 97), BR-08 the same shear, and BR-09 `en1998.2.{bridge.id}.bearing.{bearing.id}.displacement` and `.seat` (lines 110, 120). The no-spectrum path additionally emits `en1998.2.{bridge.id}.bearing` from `💡️inferences/⚖️part-evaluators/🦀️.rs:239` and `en1998.2.{bridge.id}.pier.shear` from `💡️inferences/🪨️part-details/🦀️.rs:201`. A correct trace mapping must preserve relevant fallback variants and BR-07's stated flexure and shear, rather than blindly requiring one suffix for every row.

`🌉️structure-checks/🗼️tower-modal/🦀️.rs:43` emits TW-04's `en1998.6.{tower.id}.interaction`; the same owner emits `.modal.massParticipation` and `.modal.overturning` at lines 24 and 32. The ordinary tower period and non-modal overturning use `en1998.6.{tower.id}.period` and `.overturning` in `💡️inferences/🪨️part-details/🦀️.rs:25` and `💡️inferences/⚖️part-evaluators/🦀️.rs:662`. A typed prefix plus appropriate suffix/subject test distinguishes these from Part 1 and Part 2.
