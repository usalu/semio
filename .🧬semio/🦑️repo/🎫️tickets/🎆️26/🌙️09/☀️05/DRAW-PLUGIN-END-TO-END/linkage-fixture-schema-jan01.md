# Distribution linkage fixture schema

The neutral linkage fixture did not contain sourceWitness or assetWitness, and neither its test nor any distribution source referenced them. The schema alone required and defined them. Removed those two unused properties and their requirements; the fixture, linkage runtime and concurrently added production-entry test were not edited.

Ajv initially rejected the fixture for sourceWitness (20270101T120847657Z-80697-eqjvpt). After the correction it accepted the fixture and rejected each missing remaining required property and an unknown property (20270101T120858718Z-82088-qgauu1).

The earlier Draw pressure watchdog import error was no longer present in the shared replica; both actual Chromium tests passed on rerun (20270101T120924686Z-84289-h2rs70). The separate SVG namespace failure was fixed and tested by its owner.
