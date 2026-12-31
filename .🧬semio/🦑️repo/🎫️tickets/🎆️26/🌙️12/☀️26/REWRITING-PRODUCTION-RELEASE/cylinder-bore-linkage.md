# Cylinder bore linkage

Restored missing bore-section.ts from authenticated g1-m02 (SHA-256 42aa49249ec275cfa21306ce6683edc40d0c57a0933d0895b2e590fae804ee6b). Its analytic importer has exactly the same SHA-256 on that peer and locally (4e263b2e9b89eb73f1c628624f747da20d90dfe08ca905b04dbc7f291d9c7fae). g1-m21 holds a different incompatible API; g1-m15 lacks this file.

The existing cylinder analytic suite passed all 13 tests (20261230T193906901Z-41962-dq6lh0), and direct bore module linkage and rejection of an uncertified empty source passed (20261230T193930869Z-43454-ujdy0j). The focused suite does not establish end-to-end generated-bore geometry; release integration remains necessary.
