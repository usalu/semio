@capability-en1996-1-evaluate
@oracle-en1996-1-compliance-independent
@comparison-numerical-v1
Feature: EN 1996 check outcome of committed documents
  A committed before-snapshot of the mutation fixtures is evaluated by the production report and by the independent per-wall utilisations of `../../🔮️oracles/🚦️check-outcome/🐍️.py` (compression, mid-height, slenderness and simplified method as the worst row over the load cases; declared eccentricity, shear and sliding, lateral flexure and concentrated load per load case; fire thickness, chases, movement joints, openings with lintels, reinforced masonry, bar layout, the member entries M-15, M-20, M-43, M-44, M-50, M-51, M-60 and M-61, and the floor diaphragm classification of the detailing documents `detail-rich-pass` and `detail-rich-fail`, the diaphragm displacement ratio from a PyNite shear-beam analogy). The document `masonry-design-effects` holds one wall per rule of the design effects: a wall within the limits of the simplified method that fails it, a shear wall whose favourable permanent load counts with 1.0 against its declared V_Ed, a roof wall whose slab share is taken from the design combination, and a wall with a seismic load case only. The document `masonry-combination-patterns` holds one wall per combination pattern: a beam with imposed and one with snow load, the same beam in the accidental and in the seismic situation, snow leading in the accidental situation and a wall head that lifts off.
  In the document `forgotten-entries-fail` entries that carry a demand are 0: each leaves an open row `en1996.input.<field>`, and the failures proven without them stay.
  In the document `negative-entries-fail` entries whose sign has no meaning are negative: each fails in its own row `en1996.input.<field>` under the name the editor shows. Its tendon is eccentric, and because no check carries the moment of the tendon force, that entry stays open. Its wall `wall-a` holds five edges, one more than a wall has, and fails under `supportSides`.
  In the document `entered-geometry-fail` a unit, an opening, a pier, a bar, a joint and a chase do not fit their wall: each fails as an input error, and the opening without a lintel stays open.
  In the document `fire-beyond-table` two walls need 300 min of fire resistance, more than the highest tabulated class of 240 min: the thick wall stays open, the wall too thin for 240 min fails.
  In the document `reinforced-depth` two thin walls need their vertical steel for lateral flexure: without a bar diameter the effective depth is open and so is the row, with 16 mm bars it is t − c − Ø/2 and the stronger load case fails; a thick wall carries the moment without its steel.
  The document `sqlite-example` is the example of the SQLite snapshot: a seismic document of masonry class 5 with two walls of the same id. The second wall has in-plane shear but no load case, so its axial force is unknown and M-20 stays open. Only checks whose id occurs once are named.
  In the document `no-load-case` four walls have no load case: every row that rests on a load is open and the others keep their value. The empty list fails for the load-bearing wall and the shear wall, is open for the partition whose wall ties need a wind pressure and does not apply to the partition without such a check. The fifth wall has a load case entered as 0 and is calculated.
  In the document `hidden-demand-fail` every wall has a demand that an average hides: friction at the head of a wall below a light roof, a beam on hollow units, a beam whose load is dense at mid-height, a door near the wall end, a shear wall with a door, a wall longer than 30 t, earth pressure on a wall that tension in the masonry would have to hold, four tendons that press together, and a load more than a quarter of the thickness off the axis. The rows named `fail` passed as long as the average was taken; the other named rows only rose.
  The document `shallow-bearing-fail` is the former standard example: a floor that bears only 120 mm on a wall of 365 mm. Its load stands 0.39 t off the axis, more than the third of the thickness the German annex allows (7.2), and the simplified method does not cover it. The standard example now has a bearing of 240 mm, which leaves 125 mm for an edge unit with insulation.
  Each row names one check id, its status and its utilisation: above 1 a check fails, an advisory one (bearing area, chases, joint spacing, diaphragm) warns; a pass or a warning that rests on a registry value unverified for the annex of the document is `unverifiedBasis`, a fail stays a fail; the simplified method is `notApplicable` with utilisation 0 outside its limits; entered geometry that no clause limits is `info` with utilisation 0 while it fits, an entry that is refused or does not fit fails with utilisation 1; rows were picked away from the near-limit band so the status is unambiguous.

  @id-check-outcome
  @level-quick
  @mode-differential
  Scenario Outline: <check> reports <status> on <fixture>
    Given the committed document <fixture>
    When the check "<check>" is evaluated
    Then its status is "<status>" with utilisation <utilisation> within relative tolerance <tolerance>
    Examples:
      | id | fixture | check | status | utilisation | tolerance |
      | pass-01 | shared://🧬️mutations/↔️change-in-plane-shear/✅apply/🔣️.after.json | en1996.6.1.2.compression.wall-north | unverifiedBasis | 0.826056286 | 1e-6 |
      | pass-02 | shared://🧬️mutations/↔️change-in-plane-shear/✅apply/🔣️.before.json | en1996.5.5.1.slenderness.wall-north | unverifiedBasis | 0.25521795 | 1e-6 |
      | pass-03 | shared://🧬️mutations/↔️change-slab-span/✅apply/🔣️.after.json | en1996.3.simplified.wall-north | notApplicable | 0 | 1e-6 |
      | pass-04 | shared://🧬️mutations/↔️change-in-plane-shear/✅apply/🔣️.after.json | en1996.6.1.2.compression.mid.wall-north | unverifiedBasis | 0.243040391 | 1e-6 |
      | fail-05 | shared://🧬️mutations/🧱change-support-sides/✅apply/🔣️.after.json | en1996.6.1.2.compression.wall-weak | fail | 6.91998392e+14 | 1e-6 |
      | fail-06 | shared://🧬️mutations/🧱change-support-sides/✅apply/🔣️.after.json | en1996.6.1.2.compression.mid.wall-weak | fail | 6.91998392e+14 | 1e-6 |
      | fail-07 | shared://🧬️mutations/🧱change-support-sides/✅apply/🔣️.after.json | en1996.3.simplified.wall-weak | notApplicable | 0 | 1e-6 |
      | pass-08 | shared://🚦️check-outcome/masonry-rich-pass/🔣️.json | en1996.6.1.2.eccentricity.wall-concentrated.ulsinz | unverifiedBasis | 0.273972603 | 1e-6 |
      | pass-09 | shared://🚦️check-outcome/masonry-rich-pass/🔣️.json | en1996.6.2.shear.wall-concentrated.uls-snow | unverifiedBasis | 0.38320707 | 1e-6 |
      | pass-10 | shared://🚦️check-outcome/masonry-rich-pass/🔣️.json | en1996.6.3.flexure.wall-concentrated.uls-snow | unverifiedBasis | 0.458214685 | 1e-6 |
      | pass-11 | shared://🚦️check-outcome/masonry-rich-pass/🔣️.json | en1996.6.1.3.concentrated.wall-concentrated.uls-snow.beam-C | unverifiedBasis | 0.408005351 | 1e-6 |
      | pass-12 | shared://🚦️check-outcome/masonry-rich-pass/🔣️.json | en1996.6.1.3.area.wall-concentrated.ulsinz.beam-B | unverifiedBasis | 0.136224981 | 1e-6 |
      | pass-13 | shared://🚦️check-outcome/masonry-rich-pass/🔣️.json | en1996.6.1.2.compression.mid.wall-concentrated | unverifiedBasis | 0.168866441 | 1e-6 |
      | fail-14 | shared://🚦️check-outcome/masonry-rich-fail/🔣️.json | en1996.6.1.2.eccentricity.wall-slender.ulsinz | fail | 1.42857143 | 1e-6 |
      | fail-15 | shared://🚦️check-outcome/masonry-rich-fail/🔣️.json | en1996.6.2.shear.wall-slender.uls-snow | fail | 156.014546 | 1e-6 |
      | fail-16 | shared://🚦️check-outcome/masonry-rich-fail/🔣️.json | en1996.6.3.flexure.wall-slender.uls-snow | fail | 17.0271027 | 1e-6 |
      | fail-17 | shared://🚦️check-outcome/masonry-rich-fail/🔣️.json | en1996.6.1.3.concentrated.wall-slender.ulsinz.beam-B | fail | 3.11446202 | 1e-6 |
      | fail-18 | shared://🚦️check-outcome/masonry-rich-fail/🔣️.json | en1996.6.1.2.compression.mid.wall-slender | fail | 3.48972673e+14 | 1e-6 |
      | pass-19 | shared://🚦️check-outcome/detail-rich-pass/🔣️.json | en1996.1-2.fire.wall-a | unverifiedBasis | 0.410958904 | 1e-6 |
      | pass-20 | shared://🚦️check-outcome/detail-rich-pass/🔣️.json | en1996.8.6.chase-depth.chase-1 | unverifiedBasis | 0.666666667 | 1e-6 |
      | pass-21 | shared://🚦️check-outcome/detail-rich-pass/🔣️.json | en1996.8.6.chase-extent.chase-1 | info | 0 | 1e-6 |
      | pass-22 | shared://🚦️check-outcome/detail-rich-pass/🔣️.json | en1996.8.5.joint-spacing.wall-a | unverifiedBasis | 0.208333333 | 1e-6 |
      | pass-23 | shared://🚦️check-outcome/detail-rich-pass/🔣️.json | en1996.5.4.opening.wall-a.win-1 | info | 0 | 1e-6 |
      | pass-24 | shared://🚦️check-outcome/detail-rich-pass/🔣️.json | en1996.5.4.extent.wall-a.lintels.lintel-1 | info | 0 | 1e-6 |
      | pass-25 | shared://🚦️check-outcome/detail-rich-pass/🔣️.json | en1996.5.5.lintel-cover.wall-a.win-1 | info | 0 | 1e-6 |
      | pass-26 | shared://🚦️check-outcome/detail-rich-pass/🔣️.json | en1996.8.2.bar-layout.wall-a.bar-shear | info | 0 | 1e-6 |
      | pass-27 | shared://🚦️check-outcome/detail-rich-pass/🔣️.json | en1996.6.6.reinforced.wall-a | unverifiedBasis | 0.495357143 | 1e-6 |
      | pass-28 | shared://🚦️check-outcome/detail-rich-pass/🔣️.json | en1996.9.3.diaphragm.x | unverifiedBasis | 0.909406488 | 1e-6 |
      | pass-29 | shared://🚦️check-outcome/masonry-seismic-pass/🔣️.json | en1996.6.2.shear.wall-concentrated.seismic | unverifiedBasis | 0.0798387097 | 1e-6 |
      | pass-30 | shared://🚦️check-outcome/masonry-seismic-pass/🔣️.json | en1996.6.3.flexure.wall-concentrated.seismic | unverifiedBasis | 0.101177576 | 1e-6 |
      | pass-31 | shared://🚦️check-outcome/masonry-seismic-pass/🔣️.json | en1996.6.1.3.concentrated.wall-concentrated.seismic.beam-B | unverifiedBasis | 0.160752277 | 1e-6 |
      | fail-29 | shared://🚦️check-outcome/detail-rich-fail/🔣️.json | en1996.1-2.fire.wall-b | fail | 1.37142857 | 1e-6 |
      | fail-30 | shared://🚦️check-outcome/detail-rich-fail/🔣️.json | en1996.8.6.chase-depth.chase-1 | unverifiedBasis | 2 | 1e-6 |
      | fail-31 | shared://🚦️check-outcome/detail-rich-fail/🔣️.json | en1996.8.5.joint-spacing.wall-b | unverifiedBasis | 1.5 | 1e-6 |
      | fail-32 | shared://🚦️check-outcome/detail-rich-fail/🔣️.json | en1996.5.4.opening.wall-a.win-1 | fail | 1 | 1e-6 |
      | fail-33 | shared://🚦️check-outcome/detail-rich-fail/🔣️.json | en1996.5.5.lintel-cover.wall-a.win-1 | fail | 1 | 1e-6 |
      | fail-34 | shared://🚦️check-outcome/detail-rich-fail/🔣️.json | en1996.8.2.bar-layout.wall-a.bar-shear | fail | 1 | 1e-6 |
      | fail-35 | shared://🚦️check-outcome/detail-rich-fail/🔣️.json | en1996.6.6.reinforced.wall-a | fail | 6.935 | 1e-6 |
      | fail-36 | shared://🚦️check-outcome/detail-rich-fail/🔣️.json | en1996.9.3.diaphragm.x | unverifiedBasis | 1242.90681 | 1e-6 |
      | fail-37 | shared://🚦️check-outcome/detail-extent-fail/🔣️.json | en1996.5.4.extent.wall-a.lintels.lintel-1 | fail | 1 | 1e-2 |
      | fail-38 | shared://🚦️check-outcome/detail-extent-fail/🔣️.json | en1996.5.5.1.slenderness.wall-b | fail | 1.47027935 | 1e-2 |
      | fail-39 | shared://🚦️check-outcome/detail-extent-fail/🔣️.json | en1996.6.1.3.area.wall-b.ulsinz.beam-B | unverifiedBasis | 3.41160396 | 1e-2 |
      | fail-40 | shared://🚦️check-outcome/detail-extent-fail/🔣️.json | en1996.8.6.chase-extent.chase-1 | fail | 1 | 1e-2 |
      | pass-sc-01 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.2.compression.wall-concentrated | unverifiedBasis | 0.168866441 | 1e-2 |
      | pass-sc-02 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.2.compression.mid.wall-concentrated | unverifiedBasis | 0.168866441 | 1e-2 |
      | pass-sc-03 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.5.5.1.slenderness.wall-concentrated | unverifiedBasis | 0.214238902 | 1e-2 |
      | pass-sc-04 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.3.simplified.wall-concentrated | unverifiedBasis | 0.116116315 | 1e-2 |
      | pass-sc-05 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.2.compression.wall-slender-ok | unverifiedBasis | 0.194166025 | 1e-2 |
      | pass-sc-06 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.2.compression.mid.wall-slender-ok | unverifiedBasis | 0.194166025 | 1e-2 |
      | pass-sc-07 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.5.5.1.slenderness.wall-slender-ok | unverifiedBasis | 0.277777778 | 1e-2 |
      | pass-sc-08 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.3.simplified.wall-slender-ok | unverifiedBasis | 0.114303668 | 1e-2 |
      | pass-sc-09 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.2.compression.wall-a | unverifiedBasis | 0.25000629 | 1e-2 |
      | pass-sc-10 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.2.compression.mid.wall-a | unverifiedBasis | 0.25000629 | 1e-2 |
      | pass-sc-11 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.5.5.1.slenderness.wall-a | unverifiedBasis | 0.25521795 | 1e-2 |
      | pass-sc-12 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.3.simplified.wall-a | notApplicable | 0 | 1e-2 |
      | pass-sc-13 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.2.compression.wall-b | unverifiedBasis | 0.178084209 | 1e-2 |
      | pass-sc-14 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.2.compression.mid.wall-b | unverifiedBasis | 0.178084209 | 1e-2 |
      | pass-sc-15 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.5.5.1.slenderness.wall-b | unverifiedBasis | 0.189484932 | 1e-2 |
      | pass-sc-16 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.3.simplified.wall-b | notApplicable | 0 | 1e-2 |
      | pass-sc-17 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.2.compression.wall-confined | unverifiedBasis | 0.178084209 | 1e-2 |
      | pass-sc-18 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.2.compression.mid.wall-confined | unverifiedBasis | 0.178084209 | 1e-2 |
      | pass-sc-19 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.5.5.1.slenderness.wall-confined | unverifiedBasis | 0.189484932 | 1e-2 |
      | pass-sc-20 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.3.simplified.wall-confined | notApplicable | 0 | 1e-2 |
      | pass-sc-21 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.2.eccentricity.wall-concentrated.ulsinz | unverifiedBasis | 0.273972603 | 1e-2 |
      | pass-sc-22 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.2.shear.wall-concentrated.ulsinz | unverifiedBasis | 0.119758065 | 1e-2 |
      | pass-sc-23 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.3.flexure.wall-concentrated.ulsinz | unverifiedBasis | 0.153011345 | 1e-2 |
      | pass-sc-24 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.3.concentrated.wall-concentrated.ulsinz.beam-B | unverifiedBasis | 0.255312439 | 1e-2 |
      | pass-sc-25 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.3.area.wall-concentrated.ulsinz.beam-B | unverifiedBasis | 0.136224981 | 1e-2 |
      | pass-sc-26 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.2.eccentricity.wall-concentrated.uls-snow | unverifiedBasis | 0.273972603 | 1e-2 |
      | pass-sc-27 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.2.shear.wall-concentrated.uls-snow | unverifiedBasis | 0.38320707 | 1e-2 |
      | pass-sc-28 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.3.flexure.wall-concentrated.uls-snow | unverifiedBasis | 0.458214685 | 1e-2 |
      | pass-sc-29 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.3.concentrated.wall-concentrated.uls-snow.beam-C | unverifiedBasis | 0.408005351 | 1e-2 |
      | pass-sc-30 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.3.area.wall-concentrated.uls-snow.beam-C | unverifiedBasis | 0.136224981 | 1e-2 |
      | pass-sc-31 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.2.eccentricity.wall-concentrated.seismic | unverifiedBasis | 0.273972603 | 1e-2 |
      | pass-sc-32 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.2.shear.wall-concentrated.seismic | unverifiedBasis | 0.0798387097 | 1e-2 |
      | pass-sc-33 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.3.flexure.wall-concentrated.seismic | unverifiedBasis | 0.101177576 | 1e-2 |
      | pass-sc-34 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.3.concentrated.wall-concentrated.seismic.beam-B | unverifiedBasis | 0.160752277 | 1e-2 |
      | pass-sc-35 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.3.area.wall-concentrated.seismic.beam-B | unverifiedBasis | 0.136224981 | 1e-2 |
      | pass-sc-36 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.2.eccentricity.wall-slender-ok.ulsinz | unverifiedBasis | 0.333333333 | 1e-2 |
      | pass-sc-37 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.2.shear.wall-slender-ok.ulsinz | unverifiedBasis | 0.104516129 | 1e-2 |
      | pass-sc-38 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.3.flexure.wall-slender-ok.ulsinz | unverifiedBasis | 0.156257363 | 1e-2 |
      | pass-sc-39 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.3.concentrated.wall-slender-ok.ulsinz.beam-B | unverifiedBasis | 0.255312439 | 1e-2 |
      | pass-sc-40 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.3.area.wall-slender-ok.ulsinz.beam-B | unverifiedBasis | 0.153358439 | 1e-2 |
      | pass-sc-41 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.2.eccentricity.wall-slender-ok.uls-snow | unverifiedBasis | 0.333333333 | 1e-2 |
      | pass-sc-42 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.2.shear.wall-slender-ok.uls-snow | unverifiedBasis | 0.412922345 | 1e-2 |
      | pass-sc-43 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.3.flexure.wall-slender-ok.uls-snow | unverifiedBasis | 0.514424396 | 1e-2 |
      | pass-sc-44 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.3.concentrated.wall-slender-ok.uls-snow.beam-C | unverifiedBasis | 0.410323563 | 1e-2 |
      | pass-sc-45 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.3.area.wall-slender-ok.uls-snow.beam-C | unverifiedBasis | 0.153358439 | 1e-2 |
      | pass-sc-46 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.2.eccentricity.wall-a.ulsinz | unverifiedBasis | 0.273972603 | 1e-2 |
      | pass-sc-47 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.2.shear.wall-a.ulsinz | unverifiedBasis | 0.119758065 | 1e-2 |
      | pass-sc-48 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.3.flexure.wall-a.ulsinz | unverifiedBasis | 0.2149698 | 1e-2 |
      | pass-sc-49 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.3.concentrated.wall-a.ulsinz.beam-B | unverifiedBasis | 0.255312439 | 1e-2 |
      | pass-sc-50 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.3.area.wall-a.ulsinz.beam-B | unverifiedBasis | 0.136224981 | 1e-2 |
      | pass-sc-51 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.2.eccentricity.wall-a.uls-snow | unverifiedBasis | 0.273972603 | 1e-2 |
      | pass-sc-52 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.2.shear.wall-a.uls-snow | unverifiedBasis | 0.399302616 | 1e-2 |
      | pass-sc-53 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.3.flexure.wall-a.uls-snow | unverifiedBasis | 0.643948324 | 1e-2 |
      | pass-sc-54 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.3.concentrated.wall-a.uls-snow.beam-C | unverifiedBasis | 0.408005351 | 1e-2 |
      | pass-sc-55 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.3.area.wall-a.uls-snow.beam-C | unverifiedBasis | 0.136224981 | 1e-2 |
      | pass-sc-56 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.2.eccentricity.wall-b.ulsinz | unverifiedBasis | 0.273972603 | 1e-2 |
      | pass-sc-57 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.2.shear.wall-b.ulsinz | unverifiedBasis | 0.0958064516 | 1e-2 |
      | pass-sc-58 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.3.flexure.wall-b.ulsinz | unverifiedBasis | 0.128228992 | 1e-2 |
      | pass-sc-59 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.3.concentrated.wall-b.ulsinz.beam-B | unverifiedBasis | 0.255312439 | 1e-2 |
      | pass-sc-60 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.3.area.wall-b.ulsinz.beam-B | unverifiedBasis | 0.136224981 | 1e-2 |
      | pass-sc-61 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.2.eccentricity.wall-b.uls-snow | unverifiedBasis | 0.273972603 | 1e-2 |
      | pass-sc-62 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.2.shear.wall-b.uls-snow | unverifiedBasis | 0.395481219 | 1e-2 |
      | pass-sc-63 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.3.flexure.wall-b.uls-snow | unverifiedBasis | 0.449426549 | 1e-2 |
      | pass-sc-64 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.3.concentrated.wall-b.uls-snow.beam-C | unverifiedBasis | 0.408005351 | 1e-2 |
      | pass-sc-65 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.3.area.wall-b.uls-snow.beam-C | unverifiedBasis | 0.136224981 | 1e-2 |
      | pass-sc-66 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.2.eccentricity.wall-confined.ulsinz | unverifiedBasis | 0.273972603 | 1e-2 |
      | pass-sc-67 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.2.shear.wall-confined.ulsinz | unverifiedBasis | 0.483870968 | 1e-2 |
      | pass-sc-68 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.3.flexure.wall-confined.ulsinz | unverifiedBasis | 0.128228992 | 1e-2 |
      | pass-sc-69 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.3.concentrated.wall-confined.ulsinz.beam-B | unverifiedBasis | 0.255312439 | 1e-2 |
      | pass-sc-70 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.3.area.wall-confined.ulsinz.beam-B | unverifiedBasis | 0.136224981 | 1e-2 |
      | pass-sc-71 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.2.eccentricity.wall-confined.uls-snow | unverifiedBasis | 0.273972603 | 1e-2 |
      | pass-sc-72 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.2.shear.wall-confined.uls-snow | unverifiedBasis | 0.694408822 | 1e-2 |
      | pass-sc-73 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.3.flexure.wall-confined.uls-snow | unverifiedBasis | 0.449426549 | 1e-2 |
      | pass-sc-74 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.3.concentrated.wall-confined.uls-snow.beam-C | unverifiedBasis | 0.408005351 | 1e-2 |
      | pass-sc-75 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.3.area.wall-confined.uls-snow.beam-C | unverifiedBasis | 0.136224981 | 1e-2 |
      | pass-sc-76 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.1-2.fire.wall-concentrated | unverifiedBasis | 0.410958904 | 1e-2 |
      | pass-sc-77 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.1-2.fire.wall-slender-ok | unverifiedBasis | 0.5 | 1e-2 |
      | pass-sc-78 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.1-2.fire.wall-a | unverifiedBasis | 0.410958904 | 1e-2 |
      | pass-sc-79 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.5.4.opening.wall-a.win-1 | info | 0 | 1e-2 |
      | pass-sc-80 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.5.4.extent.wall-a.openings.win-1 | info | 0 | 1e-2 |
      | pass-sc-81 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.5.4.extent.wall-a.lintels.lintel-1 | info | 0 | 1e-2 |
      | pass-sc-82 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.5.5.lintel-cover.wall-a.win-1 | info | 0 | 1e-2 |
      | pass-sc-83 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.8.2.bar-layout.wall-a.bar-shear | info | 0 | 1e-2 |
      | pass-sc-84 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.6.reinforced.wall-a | unverifiedBasis | 0.495357143 | 1e-2 |
      | pass-sc-85 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.8.5.joint-spacing.wall-a | unverifiedBasis | 0.208333333 | 1e-2 |
      | pass-sc-86 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.1-2.fire.wall-b | unverifiedBasis | 0.410958904 | 1e-2 |
      | pass-sc-87 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.6.reinforced.wall-b | unverifiedBasis | 0.521428571 | 1e-2 |
      | pass-sc-88 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.1-2.fire.wall-confined | unverifiedBasis | 0.410958904 | 1e-2 |
      | pass-sc-89 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.5.4.extent.wall-confined.piers.pier-1 | info | 0 | 1e-2 |
      | pass-sc-90 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.5.4.extent.wall-confined.piers.pier-2 | info | 0 | 1e-2 |
      | pass-sc-91 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.5.4.extent.wall-confined.confined.conf-1 | info | 0 | 1e-2 |
      | pass-sc-92 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.6.reinforced.wall-confined | unverifiedBasis | 0.521428571 | 1e-2 |
      | pass-sc-93 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.8.6.chase-depth.chase-1 | unverifiedBasis | 0.666666667 | 1e-2 |
      | pass-sc-94 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.8.6.chase-extent.chase-1 | info | 0 | 1e-2 |
      | pass-sc-95 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.9.3.diaphragm.x | unverifiedBasis | 0.947414766 | 1e-2 |
      | fail-sc-96 | shared://🚦️check-outcome/masonry-showcase-fail/🔣️.json | en1996.6.1.2.compression.wall-concentrated | fail | 1.39539829 | 1e-2 |
      | fail-sc-97 | shared://🚦️check-outcome/masonry-showcase-fail/🔣️.json | en1996.6.1.3.concentrated.wall-concentrated.uls-snow.beam-C | fail | 2.72003567 | 1e-2 |
      | fail-sc-98 | shared://🚦️check-outcome/masonry-showcase-fail/🔣️.json | en1996.6.1.3.concentrated.wall-concentrated.seismic.beam-B | fail | 1.37787666 | 1e-2 |
      | fail-sc-99 | shared://🚦️check-outcome/masonry-showcase-fail/🔣️.json | en1996.6.3.flexure.wall-slender-ok.uls-snow | fail | 2.05701492 | 1e-2 |
      | fail-sc-100 | shared://🚦️check-outcome/masonry-showcase-fail/🔣️.json | en1996.1-2.fire.wall-b | fail | 1.30434783 | 1e-2 |
      | fail-sc-101 | shared://🚦️check-outcome/masonry-showcase-fail/🔣️.json | en1996.8.6.chase-depth.chase-1 | unverifiedBasis | 3.33333333 | 1e-2 |
      | fail-41 | shared://🚦️check-outcome/detail-chase-warning/🔣️.json | en1996.8.6.chase-cumulative.wall-a | unverifiedBasis | 1.07692308 | 1e-6 |
      | pass-42 | shared://🚦️check-outcome/detail-chase-warning/🔣️.json | en1996.8.6.chase-depth.chase-1 | unverifiedBasis | 0.666666667 | 1e-6 |
      | pass-43 | shared://🚦️check-outcome/detail-chase-warning/🔣️.json | en1996.8.6.chase-depth.chase-2 | unverifiedBasis | 1 | 1e-6 |
      | fail-44 | shared://🚦️check-outcome/detail-chase-warning/🔣️.json | en1996.8.6.chase-depth.chase-3 | unverifiedBasis | 20000000 | 1e-6 |
      | pass-45 | shared://🚦️check-outcome/detail-chase-warning/🔣️.json | en1996.8.6.chase-depth.chase-4 | unverifiedBasis | 1 | 1e-6 |
      | pass-46 | shared://🚦️check-outcome/detail-chase-warning/🔣️.json | en1996.8.6.chase-distance.chase-1 | unverifiedBasis | 0.631578947 | 1e-6 |
      | fail-47 | shared://🚦️check-outcome/detail-chase-warning/🔣️.json | en1996.8.6.chase-distance.chase-2 | unverifiedBasis | 2.25 | 1e-6 |
      | pass-48 | shared://🚦️check-outcome/detail-chase-warning/🔣️.json | en1996.8.6.chase-distance.chase-3 | unverifiedBasis | 0.333333333 | 1e-6 |
      | pass-49 | shared://🚦️check-outcome/detail-chase-warning/🔣️.json | en1996.8.6.chase-distance.chase-4 | unverifiedBasis | 0.631578947 | 1e-6 |
      | pass-50 | shared://🚦️check-outcome/detail-chase-warning/🔣️.json | en1996.8.6.chase-extent.chase-1 | info | 0 | 1e-6 |
      | pass-51 | shared://🚦️check-outcome/detail-chase-warning/🔣️.json | en1996.8.6.chase-extent.chase-2 | info | 0 | 1e-6 |
      | pass-52 | shared://🚦️check-outcome/detail-chase-warning/🔣️.json | en1996.8.6.chase-extent.chase-3 | info | 0 | 1e-6 |
      | pass-53 | shared://🚦️check-outcome/detail-chase-warning/🔣️.json | en1996.8.6.chase-extent.chase-4 | info | 0 | 1e-6 |
      | pass-54 | shared://🚦️check-outcome/detail-chase-warning/🔣️.json | en1996.8.6.chase-width.chase-1 | unverifiedBasis | 0.25 | 1e-6 |
      | fail-55 | shared://🚦️check-outcome/detail-chase-warning/🔣️.json | en1996.8.6.chase-width.chase-2 | unverifiedBasis | 1.75 | 1e-6 |
      | fail-56 | shared://🚦️check-outcome/detail-chase-warning/🔣️.json | en1996.8.6.chase-width.chase-4 | unverifiedBasis | 1.5 | 1e-6 |
      | fail-de-01 | shared://🚦️check-outcome/masonry-design-effects/🔣️.json | en1996.3.simplified.wall-overloaded | fail | 1.40363745 | 1e-6 |
      | fail-de-02 | shared://🚦️check-outcome/masonry-design-effects/🔣️.json | en1996.6.2.shear.wall-braced.ulsinz | fail | 2.5 | 1e-6 |
      | pass-de-03 | shared://🚦️check-outcome/masonry-design-effects/🔣️.json | en1996.6.1.2.compression.wall-roof | unverifiedBasis | 0.135140552 | 1e-6 |
      | pass-de-04 | shared://🚦️check-outcome/masonry-design-effects/🔣️.json | en1996.6.1.2.compression.wall-seismic | unverifiedBasis | 0.201937959 | 1e-6 |
      | pass-pattern-de-01 | shared://🚦️check-outcome/masonry-combination-patterns/🔣️.json | en1996.6.1.3.concentrated.beam-imposed.lc.beam | unverifiedBasis | 0.375238741 | 1e-6 |
      | pass-pattern-de-02 | shared://🚦️check-outcome/masonry-combination-patterns/🔣️.json | en1996.6.1.3.concentrated.beam-snow.lc.beam | unverifiedBasis | 0.375238741 | 1e-6 |
      | pass-pattern-de-03 | shared://🚦️check-outcome/masonry-combination-patterns/🔣️.json | en1996.6.1.3.concentrated.beam-accidental.lc.beam | unverifiedBasis | 0.0921419576 | 1e-6 |
      | pass-pattern-de-04 | shared://🚦️check-outcome/masonry-combination-patterns/🔣️.json | en1996.6.1.3.concentrated.beam-seismic.lc.beam | unverifiedBasis | 0.063790586 | 1e-6 |
      | pass-pattern-de-05 | shared://🚦️check-outcome/masonry-combination-patterns/🔣️.json | en1996.6.1.2.compression.beam-imposed | unverifiedBasis | 0.241775856 | 1e-6 |
      | pass-pattern-de-06 | shared://🚦️check-outcome/masonry-combination-patterns/🔣️.json | en1996.6.1.2.compression.beam-seismic | unverifiedBasis | 0.111647868 | 1e-6 |
      | pass-pattern-de-07 | shared://🚦️check-outcome/masonry-combination-patterns/🔣️.json | en1996.6.1.2.compression.snow-accidental | unverifiedBasis | 0.11988731 | 1e-6 |
      | pass-pattern-de-08 | shared://🚦️check-outcome/masonry-combination-patterns/🔣️.json | en1996.3.simplified.snow-accidental | unverifiedBasis | 0.165266167 | 1e-6 |
      | fail-pattern-de-09 | shared://🚦️check-outcome/masonry-combination-patterns/🔣️.json | en1996.6.1.2.compression.uplift | fail | 6.6e13 | 1e-6 |
      | fail-pattern-de-10 | shared://🚦️check-outcome/masonry-combination-patterns/🔣️.json | en1996.6.1.3.concentrated.uplift.lc.beam | fail | 7.5e13 | 1e-6 |
      | pass-member-01 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.m-15.pier-compression.wall-confined.piers.pier-1 | unverifiedBasis | 0.178084209 | 1e-6 |
      | pass-member-02 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.m-20.v-rd.wall-confined.inplane | unverifiedBasis | 0.0785578772 | 1e-6 |
      | pass-member-03 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.m-20.stability.wall-confined.inplane | unverifiedBasis | 0.223157518 | 1e-6 |
      | shear-moment-01 | shared://🚦️check-outcome/masonry-design-effects/🔣️.json | en1996.m-20.stability.wall-braced.inplane | unverifiedBasis | 0.421817377 | 1e-6 |
      | pass-member-04 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.m-43.col-reinforcement.wall-confined.confined.conf-1 | unverifiedBasis | 0.746268657 | 1e-6 |
      | pass-member-05 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.m-43.col-spacing.wall-confined.confined.conf-1 | unverifiedBasis | 0.875 | 1e-6 |
      | pass-member-06 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.m-43.shear.wall-confined.confined.conf-1 | unverifiedBasis | 0.0933997509 | 1e-6 |
      | pass-member-07 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.m-44.initial-stress.wall-confined.prestress.ps-1 | unverifiedBasis | 0.11299435 | 1e-6 |
      | pass-member-08 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.m-44.compression.wall-confined.prestress.ps-1 | unverifiedBasis | 0.170522065 | 1e-6 |
      | pass-member-09 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.m-51.anchor.wall-confined.ties.tie-1.anchor | unverifiedBasis | 0.396 | 1e-6 |
      | pass-member-10 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.m-51.ring-tie.wall-confined.ties.tie-1.anchor | unverifiedBasis | 0.75 | 1e-6 |
      | pass-member-11 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.m-60.cover.wall-confined.durability | unverifiedBasis | 0.666666667 | 1e-6 |
      | pass-member-12 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.m-61.l-over-d.wall-a.lintels.lintel-1.serviceability | unverifiedBasis | 0.28 | 1e-6 |
      | pass-member-13 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.m-61.lintel-deflection.wall-a.lintels.lintel-1.serviceability | unverifiedBasis | 0.197892292 | 1e-6 |
      | fail-member-14 | shared://🚦️check-outcome/masonry-showcase-fail/🔣️.json | en1996.m-43.col-reinforcement.wall-confined.confined.conf-1 | fail | 3 | 1e-6 |
      | fail-member-15 | shared://🚦️check-outcome/masonry-showcase-fail/🔣️.json | en1996.m-50.density.wall-confined.ties.tie-1.cavity | fail | 55 | 1e-6 |
      | fail-member-16 | shared://🚦️check-outcome/masonry-showcase-fail/🔣️.json | en1996.m-50.tie-force.wall-confined.ties.tie-1.cavity | fail | 1.584 | 1e-6 |
      | open-forgotten-01 | shared://🚦️check-outcome/forgotten-entries-fail/🔣️.json | en1996.input.eccentricityBottomM.wall-slender | unverifiedBasis | 0 | 1e-6 |
      | open-forgotten-02 | shared://🚦️check-outcome/forgotten-entries-fail/🔣️.json | en1996.input.inPlaneShearN.wall-slender | unverifiedBasis | 0 | 1e-6 |
      | open-forgotten-03 | shared://🚦️check-outcome/forgotten-entries-fail/🔣️.json | en1996.input.forceN.wall-slender.prestress.tendon-1 | unverifiedBasis | 0 | 1e-6 |
      | open-forgotten-04 | shared://🚦️check-outcome/forgotten-entries-fail/🔣️.json | en1996.input.qPWindPa.wall-slender.loadCases.ulsinz | unverifiedBasis | 0 | 1e-6 |
      | open-forgotten-05 | shared://🚦️check-outcome/forgotten-entries-fail/🔣️.json | en1996.input.forceN.wall-slender.loadCases.ulsinz.concentrated.beam-B | unverifiedBasis | 0 | 1e-6 |
      | open-forgotten-06 | shared://🚦️check-outcome/forgotten-entries-fail/🔣️.json | en1996.input.gKSlabN.wall-slender.loadCases.uls-snow | unverifiedBasis | 0 | 1e-6 |
      | open-forgotten-07 | shared://🚦️check-outcome/forgotten-entries-fail/🔣️.json | en1996.input.qKImposedPa.wall-slender.loadCases.uls-snow | unverifiedBasis | 0 | 1e-6 |
      | open-forgotten-08 | shared://🚦️check-outcome/forgotten-entries-fail/🔣️.json | en1996.m-20.input.wall-shear.inplane | unverifiedBasis | 0 | 1e-6 |
      | open-forgotten-09 | shared://🚦️check-outcome/forgotten-entries-fail/🔣️.json | en1996.input.diaphragmStiffnessNPerM.building | unverifiedBasis | 0 | 1e-6 |
      | fail-forgotten-10 | shared://🚦️check-outcome/forgotten-entries-fail/🔣️.json | en1996.6.1.2.eccentricity.wall-slender.ulsinz | fail | 1.42857143 | 1e-6 |
      | fail-forgotten-11 | shared://🚦️check-outcome/forgotten-entries-fail/🔣️.json | en1996.6.2.shear.wall-slender.uls-snow | fail | 238.493233 | 1e-6 |
      | fail-negative-01 | shared://🚦️check-outcome/negative-entries-fail/🔣️.json | en1996.input.qKImposedPa.wall-concentrated.loadCases.ulsinz | fail | 1 | 1e-6 |
      | fail-negative-02 | shared://🚦️check-outcome/negative-entries-fail/🔣️.json | en1996.input.qKSnowPa.wall-concentrated.loadCases.ulsinz | fail | 1 | 1e-6 |
      | fail-negative-03 | shared://🚦️check-outcome/negative-entries-fail/🔣️.json | en1996.input.qPWindPa.wall-concentrated.loadCases.ulsinz | fail | 1 | 1e-6 |
      | fail-negative-04 | shared://🚦️check-outcome/negative-entries-fail/🔣️.json | en1996.input.hKEarthN.wall-concentrated.loadCases.ulsinz | fail | 1 | 1e-6 |
      | fail-negative-05 | shared://🚦️check-outcome/negative-entries-fail/🔣️.json | en1996.input.densityKgM3.wall-concentrated | fail | 1 | 1e-6 |
      | fail-negative-06 | shared://🚦️check-outcome/negative-entries-fail/🔣️.json | en1996.input.positionM.wall-concentrated.loadCases.ulsinz.concentrated.beam-B | fail | 1 | 1e-6 |
      | fail-negative-07 | shared://🚦️check-outcome/negative-entries-fail/🔣️.json | en1996.input.positionM.wall-a.openings.win-1 | fail | 1 | 1e-6 |
      | fail-negative-08 | shared://🚦️check-outcome/negative-entries-fail/🔣️.json | en1996.input.positionM.wall-a.lintels.lintel-1 | fail | 1 | 1e-6 |
      | fail-negative-09 | shared://🚦️check-outcome/negative-entries-fail/🔣️.json | en1996.input.positionM.wall-confined.piers.pier-1 | fail | 1 | 1e-6 |
      | fail-negative-10 | shared://🚦️check-outcome/negative-entries-fail/🔣️.json | en1996.input.positionM.wall-confined.ties.tie-1 | fail | 1 | 1e-6 |
      | fail-negative-11 | shared://🚦️check-outcome/negative-entries-fail/🔣️.json | en1996.input.positionM.wall-confined.prestress.ps-1 | fail | 1 | 1e-6 |
      | fail-negative-12 | shared://🚦️check-outcome/negative-entries-fail/🔣️.json | en1996.input.positionM.wall-confined.confined.conf-1 | fail | 1 | 1e-6 |
      | fail-negative-13 | shared://🚦️check-outcome/negative-entries-fail/🔣️.json | en1996.input.positionM.wall-confined.flanges.fl-1 | fail | 1 | 1e-6 |
      | fail-negative-14 | shared://🚦️check-outcome/negative-entries-fail/🔣️.json | en1996.input.levelM.wall-confined.ties.tie-1 | fail | 1 | 1e-6 |
      | fail-negative-15 | shared://🚦️check-outcome/negative-entries-fail/🔣️.json | en1996.input.forceN.wall-confined.prestress.ps-1 | fail | 1 | 1e-6 |
      | open-negative-16 | shared://🚦️check-outcome/negative-entries-fail/🔣️.json | en1996.input.eccentricityM.wall-confined.prestress.ps-1 | unverifiedBasis | 0 | 1e-6 |
      | fail-above-maximum-17 | shared://🚦️check-outcome/negative-entries-fail/🔣️.json | en1996.input.supportSides.wall-a | fail | 1 | 1e-6 |
      | fail-geometry-01 | shared://🚦️check-outcome/entered-geometry-fail/🔣️.json | en1996.input.unitWidthM.wall-b | fail | 1 | 1e-6 |
      | fail-geometry-02 | shared://🚦️check-outcome/entered-geometry-fail/🔣️.json | en1996.5.4.opening.wall-a.win-1 | fail | 1 | 1e-6 |
      | open-geometry-03 | shared://🚦️check-outcome/entered-geometry-fail/🔣️.json | en1996.5.5.lintel-cover.wall-a.win-1 | unverifiedBasis | 0 | 1e-6 |
      | fail-geometry-04 | shared://🚦️check-outcome/entered-geometry-fail/🔣️.json | en1996.5.4.extent.wall-confined.piers.pier-1 | fail | 1 | 1e-6 |
      | fail-geometry-05 | shared://🚦️check-outcome/entered-geometry-fail/🔣️.json | en1996.8.2.bar-layout.wall-a.bar-shear | fail | 1 | 1e-6 |
      | fail-geometry-06 | shared://🚦️check-outcome/entered-geometry-fail/🔣️.json | en1996.8.5.joint-position.joint-1 | fail | 1 | 1e-6 |
      | fail-geometry-07 | shared://🚦️check-outcome/entered-geometry-fail/🔣️.json | en1996.8.6.chase-extent.chase-1 | fail | 1 | 1e-6 |
      | depth-01 | shared://🚦️check-outcome/reinforced-depth/🔣️.json | en1996.6.3.flexure.wall-a.uls-snow | unverifiedBasis | 0.90087423 | 1e-6 |
      | depth-02 | shared://🚦️check-outcome/reinforced-depth/🔣️.json | en1996.6.3.flexure.wall-thin-open.ulsinz | unverifiedBasis | 0 | 1e-6 |
      | depth-03 | shared://🚦️check-outcome/reinforced-depth/🔣️.json | en1996.6.3.flexure.wall-thin-open.uls-snow | unverifiedBasis | 0 | 1e-6 |
      | depth-04 | shared://🚦️check-outcome/reinforced-depth/🔣️.json | en1996.6.3.flexure.wall-thin-bars.ulsinz | unverifiedBasis | 0.462988905 | 1e-6 |
      | depth-05 | shared://🚦️check-outcome/reinforced-depth/🔣️.json | en1996.6.3.flexure.wall-thin-bars.uls-snow | fail | 1.08175457 | 1e-6 |
      | depth-06 | shared://🚦️check-outcome/reinforced-depth/🔣️.json | en1996.m-40.input.wall-thin-open | unverifiedBasis | 0 | 1e-6 |
      | fire-01 | shared://🚦️check-outcome/fire-beyond-table/🔣️.json | en1996.1-2.fire.wall-thick | unverifiedBasis | 0 | 1e-6 |
      | fire-02 | shared://🚦️check-outcome/fire-beyond-table/🔣️.json | en1996.1-2.fire.wall-thin | fail | 2.08695652 | 1e-6 |
      | sqlite-01 | shared://🚦️check-outcome/sqlite-example/🔣️.json | en1996.m-20.v-rd.duplicate wall 世界.inplane | unverifiedBasis | 0.183803695 | 1e-6 |
      | sqlite-02 | shared://🚦️check-outcome/sqlite-example/🔣️.json | en1996.m-20.stability.duplicate wall 世界.inplane | unverifiedBasis | 0.380866108 | 1e-6 |
      | sqlite-03 | shared://🚦️check-outcome/sqlite-example/🔣️.json | en1996.m-20.input.duplicate wall 世界.inplane | unverifiedBasis | 0 | 1e-6 |
      | sqlite-04 | shared://🚦️check-outcome/sqlite-example/🔣️.json | en1996.m-34.height.duplicate wall 世界.soil | fail | 1.05769231 | 1e-6 |
      | sqlite-05 | shared://🚦️check-outcome/sqlite-example/🔣️.json | en1996.m-34.thickness.duplicate wall 世界.soil | unverifiedBasis | 0.657534247 | 1e-6 |
      | sqlite-06 | shared://🚦️check-outcome/sqlite-example/🔣️.json | en1996.m-34.n-min.duplicate wall 世界.soil | unverifiedBasis | 0.951661471 | 1e-6 |
      | sqlite-07 | shared://🚦️check-outcome/sqlite-example/🔣️.json | en1996.m-34.n-max.duplicate wall 世界.soil | fail | 1.11620985 | 1e-6 |
      | sqlite-08 | shared://🚦️check-outcome/sqlite-example/🔣️.json | en1996.m-60.admissible.duplicate wall 世界.durability | fail | 2 | 1e-6 |
      | sqlite-09 | shared://🚦️check-outcome/sqlite-example/🔣️.json | en1996.m-60.cover.duplicate wall 世界.durability | fail | 1.14285714 | 1e-6 |
      | no-load-01 | shared://🚦️check-outcome/no-load-case/🔣️.json | en1996.loads.empty.wall-bearing | fail | 1 | 1e-6 |
      | no-load-02 | shared://🚦️check-outcome/no-load-case/🔣️.json | en1996.3.simplified.wall-bearing | notApplicable | 0 | 1e-6 |
      | no-load-03 | shared://🚦️check-outcome/no-load-case/🔣️.json | en1996.m-80.span.wall-bearing.simplified | unverifiedBasis | 0 | 1e-6 |
      | no-load-04 | shared://🚦️check-outcome/no-load-case/🔣️.json | en1996.m-80.imposed.wall-bearing.simplified | unverifiedBasis | 0 | 1e-6 |
      | no-load-05 | shared://🚦️check-outcome/no-load-case/🔣️.json | en1996.loads.empty.wall-members | fail | 1 | 1e-6 |
      | no-load-06 | shared://🚦️check-outcome/no-load-case/🔣️.json | en1996.m-15.pier-length.wall-members.piers.pier-1 | unverifiedBasis | 0.555555556 | 1e-6 |
      | no-load-07 | shared://🚦️check-outcome/no-load-case/🔣️.json | en1996.m-15.pier-compression.wall-members.piers.pier-1 | unverifiedBasis | 0 | 1e-6 |
      | no-load-08 | shared://🚦️check-outcome/no-load-case/🔣️.json | en1996.m-20.input.wall-members.inplane | unverifiedBasis | 0 | 1e-6 |
      | no-load-09 | shared://🚦️check-outcome/no-load-case/🔣️.json | en1996.m-34.height.wall-members.soil | fail | 1.05769231 | 1e-6 |
      | no-load-10 | shared://🚦️check-outcome/no-load-case/🔣️.json | en1996.m-34.n-min.wall-members.soil | unverifiedBasis | 0 | 1e-6 |
      | no-load-11 | shared://🚦️check-outcome/no-load-case/🔣️.json | en1996.m-34.n-max.wall-members.soil | unverifiedBasis | 0 | 1e-6 |
      | no-load-12 | shared://🚦️check-outcome/no-load-case/🔣️.json | en1996.m-40.m-rd.wall-members | unverifiedBasis | 0 | 1e-6 |
      | no-load-13 | shared://🚦️check-outcome/no-load-case/🔣️.json | en1996.m-42.m-rd-n.wall-members.bars.bar-deep.deep | unverifiedBasis | 0 | 1e-6 |
      | no-load-14 | shared://🚦️check-outcome/no-load-case/🔣️.json | en1996.m-44.initial-stress.wall-members.prestress.ps-1 | unverifiedBasis | 0.11299435 | 1e-6 |
      | no-load-15 | shared://🚦️check-outcome/no-load-case/🔣️.json | en1996.m-44.compression.wall-members.prestress.ps-1 | unverifiedBasis | 0 | 1e-6 |
      | no-load-16 | shared://🚦️check-outcome/no-load-case/🔣️.json | en1996.m-51.anchor.wall-members.ties.tie-1.anchor | unverifiedBasis | 0 | 1e-6 |
      | no-load-17 | shared://🚦️check-outcome/no-load-case/🔣️.json | en1996.m-51.ring-tie.wall-members.ties.tie-1.anchor | unverifiedBasis | 0.75 | 1e-6 |
      | no-load-18 | shared://🚦️check-outcome/no-load-case/🔣️.json | en1996.m-82.v-rd.wall-members.simplified-shear | unverifiedBasis | 0 | 1e-6 |
      | no-load-19 | shared://🚦️check-outcome/no-load-case/🔣️.json | en1996.m-91.n-rd-fi.wall-members.isotherm | unverifiedBasis | 0 | 1e-6 |
      | no-load-20 | shared://🚦️check-outcome/no-load-case/🔣️.json | en1996.3.basement.wall-members | unverifiedBasis | 0 | 1e-6 |
      | no-load-21 | shared://🚦️check-outcome/no-load-case/🔣️.json | en1996.3.simplified.wall-members | notApplicable | 0 | 1e-6 |
      | no-load-22 | shared://🚦️check-outcome/no-load-case/🔣️.json | en1996.loads.empty.partition-tied | unverifiedBasis | 0 | 1e-6 |
      | no-load-23 | shared://🚦️check-outcome/no-load-case/🔣️.json | en1996.m-50.density.partition-tied.ties.tie-1.cavity | fail | 15 | 1e-6 |
      | no-load-24 | shared://🚦️check-outcome/no-load-case/🔣️.json | en1996.m-50.tie-force.partition-tied.ties.tie-1.cavity | unverifiedBasis | 0 | 1e-6 |
      | no-load-25 | shared://🚦️check-outcome/no-load-case/🔣️.json | en1996.loads.empty.partition-plain | notApplicable | 0 | 1e-6 |
      | no-load-26 | shared://🚦️check-outcome/no-load-case/🔣️.json | en1996.m-50.tie-force.partition-zero.ties.tie-1.cavity | unverifiedBasis | 0 | 1e-6 |
      | hidden-01-roof | shared://🚦️check-outcome/hidden-demand-fail/🔣️.json | en1996.6.2.shear.wall-roof.ulsinz | fail | 1.65 | 1e-5 |
      | hidden-02-hollow | shared://🚦️check-outcome/hidden-demand-fail/🔣️.json | en1996.6.1.3.concentrated.wall-hollow.ulsinz.c1 | fail | 1.44373106 | 1e-5 |
      | hidden-03-beam | shared://🚦️check-outcome/hidden-demand-fail/🔣️.json | en1996.6.1.2.compression.mid.wall-beam | fail | 1.275382 | 1e-5 |
      | hidden-04-door | shared://🚦️check-outcome/hidden-demand-fail/🔣️.json | en1996.6.1.2.compression.wall-door | fail | 1.29346215 | 1e-5 |
      | hidden-05-door-mid | shared://🚦️check-outcome/hidden-demand-fail/🔣️.json | en1996.6.1.2.compression.mid.wall-door | fail | 1.29346215 | 1e-5 |
      | hidden-06-in-plane | shared://🚦️check-outcome/hidden-demand-fail/🔣️.json | en1996.m-20.v-rd.wall-shear.inplane | fail | 1.43431387 | 1e-5 |
      | hidden-07-in-plane-shear | shared://🚦️check-outcome/hidden-demand-fail/🔣️.json | en1996.6.2.shear.wall-shear.ulsinz | fail | 1.85062222 | 1e-5 |
      | hidden-08-long | shared://🚦️check-outcome/hidden-demand-fail/🔣️.json | en1996.5.5.1.slenderness.wall-long | fail | 1.0628 | 1e-5 |
      | hidden-09-soil | shared://🚦️check-outcome/hidden-demand-fail/🔣️.json | en1996.6.3.flexure.wall-soil.ulsinz | fail | 1.27079542 | 1e-5 |
      | hidden-10-soil-head | shared://🚦️check-outcome/hidden-demand-fail/🔣️.json | en1996.6.2.shear.wall-soil.ulsinz | fail | 2 | 1e-5 |
      | hidden-11-tendons | shared://🚦️check-outcome/hidden-demand-fail/🔣️.json | en1996.m-44.compression.wall-tendons.prestress.p1 | fail | 1.09515748 | 1e-5 |
      | place-01 | shared://🚦️check-outcome/masonry-showcase-pass/🔣️.json | en1996.6.1.3.place.wall-a.ulsinz.beam-B | unverifiedBasis | 0 | 1e-6 |
      | hidden-12-soil-mid | shared://🚦️check-outcome/hidden-demand-fail/🔣️.json | en1996.6.1.2.compression.mid.wall-soil | fail | 3.41357e+13 | 1e-5 |
      | hidden-13-door-height | shared://🚦️check-outcome/hidden-demand-fail/🔣️.json | en1996.5.5.1.slenderness.wall-door | unverifiedBasis | 0.436508 | 1e-5 |
      | hidden-14-offset-height | shared://🚦️check-outcome/hidden-demand-fail/🔣️.json | en1996.5.5.1.slenderness.wall-offset | unverifiedBasis | 0.515495087 | 1e-5 |
      | hidden-15-offset-mid | shared://🚦️check-outcome/hidden-demand-fail/🔣️.json | en1996.6.1.2.compression.mid.wall-offset | unverifiedBasis | 0.781844127 | 1e-5 |
      | planned-01-shallow | shared://🚦️check-outcome/shallow-bearing-fail/🔣️.json | en1996.7.2.eccentricity.wall-shallow.ulsinz | fail | 1.17123288 | 1e-6 |
      | planned-02-buildable | shared://🚦️check-outcome/masonry-rich-pass/🔣️.json | en1996.7.2.eccentricity.wall-concentrated.ulsinz | unverifiedBasis | 0.678082192 | 1e-6 |
