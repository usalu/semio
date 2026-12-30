@capability-iso16757-1-evaluate
@oracle-iso16757-1-check-outcome
@comparison-numerical-v1
Feature: ISO 16757 check outcome of committed documents
  The demo document of the route is evaluated before and after its script recursion limit rises from 64 to 1200, by the production report and by the exact-fraction oracle `../../🔮️oracles/🚦️check-outcome/🐍️.py`.
  1200 levels exceed the 1000 levels of the script sandbox, so the capacity check turns from information to an open row. The ceilings bound this project's sandbox, they are not values of the standard, so staying below them is no pass and exceeding them is no failure.
  A second document leaves entries out. A missing entry never passes a check: each row it touches stays open with utilisation 0 and names the field. The single findings are in `../🧫️fixtures/🕳️forgotten-entries/🔣️.json`.

  @id-check-outcome
  @level-quick
  @mode-differential
  Scenario Outline: <check> reports <status> on <fixture>
    Given the committed document <fixture>
    When the check "<check>" is evaluated
    Then its status is "<status>" with utilisation <utilisation> within relative tolerance <tolerance>
    Examples:
      | id | fixture | check | status | utilisation | tolerance |
      | info-01 | shared://🧬️mutations/🚦️change-script-limits/✅apply/🔣️.before.json | iso16757.5.8.scriptLimits.capacity | info | 0 | 1e-6 |
      | open-02 | shared://🧬️mutations/🚦️change-script-limits/✅apply/🔣️.after.json | iso16757.5.8.scriptLimits.capacity | unverifiedBasis | 0 | 1e-6 |
      | info-03 | shared://🧬️mutations/🚦️change-script-limits/🎚️every/🔣️.before.json | iso16757.5.8.scriptLimits.capacity | info | 0 | 1e-6 |
      | info-04 | shared://🧬️mutations/🚦️change-script-limits/🎚️every/🔣️.after.json | iso16757.5.8.scriptLimits.capacity | info | 0 | 1e-6 |
      | open-05 | shared://🕳️forgotten-entries/📄️document.json | iso16757.1.3.1.uniqueIds | unverifiedBasis | 0 | 1e-6 |
      | open-06 | shared://🕳️forgotten-entries/📄️document.json | iso16757.1.5.2.required.product-cv.prop-dn | unverifiedBasis | 0 | 1e-6 |
      | open-07 | shared://🕳️forgotten-entries/📄️document.json | iso16757.1.5.3.values.variant:variant-50.prop-dn | unverifiedBasis | 0 | 1e-6 |
      | open-08 | shared://🕳️forgotten-entries/📄️document.json | iso16757.1.6.paramAllowed.product-cv.dn.1 | unverifiedBasis | 0 | 1e-6 |
      | open-09 | shared://🕳️forgotten-entries/📄️document.json | iso16757.1.6.valueEntry.catalogue.products[id=product-cv].variants[id=variant-50].propertyValues[0].value | unverifiedBasis | 0 | 1e-6 |
      | open-10 | shared://🕳️forgotten-entries/📄️document.json | iso16757.1.6.valueEntry.catalogue.products[id=product-cv].parameterDomains[0].allowedValues[1] | unverifiedBasis | 0 | 1e-6 |
      | open-11 | shared://🕳️forgotten-entries/📄️document.json | iso16757.1.6.valueEntry.selection.constraints[0].value | unverifiedBasis | 0 | 1e-6 |
      | open-12 | shared://🕳️forgotten-entries/📄️document.json | iso16757.1.6.cardinality.prop-dn | unverifiedBasis | 0 | 1e-6 |
      | open-13 | shared://🕳️forgotten-entries/📄️document.json | iso16757.1.6.unitDim.prop-dn | unverifiedBasis | 0 | 1e-6 |
      | open-14 | shared://🕳️forgotten-entries/📄️document.json | iso16757.4.5.1.property.prop-dn | unverifiedBasis | 0 | 1e-6 |
      | open-15 | shared://🕳️forgotten-entries/📄️document.json | iso16757.4.5.1.constraint.prop-dn.0 | unverifiedBasis | 0 | 1e-6 |
      | open-16 | shared://🕳️forgotten-entries/📄️document.json | iso16757.1.4.2.constraintId.constraint-0 | unverifiedBasis | 0 | 1e-6 |
      | open-17 | shared://🕳️forgotten-entries/📄️document.json | iso16757.1.4.2.constraintVal.constraint-0 | unverifiedBasis | 0 | 1e-6 |
      | open-18 | shared://🕳️forgotten-entries/📄️document.json | iso16757.1.4.2.selection | unverifiedBasis | 0 | 1e-6 |
      | open-19 | shared://🕳️forgotten-entries/📄️document.json | iso16757.4.4.3.structure | unverifiedBasis | 0 | 1e-6 |
      | open-20 | shared://🕳️forgotten-entries/📄️document.json | iso16757.4.4.relCard.rel-part | unverifiedBasis | 0 | 1e-6 |
      | open-21 | shared://🕳️forgotten-entries/📄️document.json | iso16757.2.5.1.objectId.geom-valve-50 | unverifiedBasis | 0 | 1e-6 |
      | open-22 | shared://🕳️forgotten-entries/📄️document.json | iso16757.2.7.1.volume.geom-valve-50 | unverifiedBasis | 0 | 1e-6 |
      | open-23 | shared://🕳️forgotten-entries/📄️document.json | iso16757.5.6.10.partNumber | unverifiedBasis | 0 | 1e-6 |
