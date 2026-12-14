# Storey Quantity Frontier

After material relationship #4226, both historical House captures emit four source storeys in order. Each has GrossHeight and NetHeight length quantities, an element quantity set, and a relation to its issued storey. The four heights are 2.4, 2.6, 2.8 and 2.7 metres; the first group occupies #4227–4230 and all four end at #4242. The warm exporter uses the original storey height for both quantities and forms both rooted relationship keys from the storey key followed by `:Qto_BuildingStoreyBaseQuantities`.

The private source cursor binds the material publication frontier and the complete source storey inventory, and lends the original key, height and issued storey receipt. A separate private length-row donor constructs the first two quantity rows with a paid decimal encoder. Both passed rustfmt parsing but neither has been type-checked or fixture-run. The quantity set, property relation and ordered publisher still need implementation. The IfcOpenShell oracle `verify-house-storey-quantity-frontier.py` passed against both historical captures.

## Staged publisher

Private donors now stage the quantity set and relation rows and a sequential publisher for the complete storey inventory. The publisher checks each appended row before advancing, including paid bytewise decimal verification and the source-derived rooted identifiers. All four donors passed rustfmt parsing. They have not been type-checked, fixture-run, or mounted; the earlier statement that these rows were not yet implemented refers to the previous source-cursor stage.
