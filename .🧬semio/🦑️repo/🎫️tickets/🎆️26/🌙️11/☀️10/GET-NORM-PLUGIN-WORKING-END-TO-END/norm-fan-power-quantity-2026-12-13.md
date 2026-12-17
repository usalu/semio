# Norm Fan Power Quantity

The shared compliance quantity now has the `FanPower` kind with its existing `W/(m³/s)` unit family and display. Pressure remains a distinct quantity, displayed in Pa. The canonical report JSON schema and Rust, TypeScript, GraphQL and Proto mirrors agree. This also repairs the report mirrors for the pre-existing `EnergyPerArea` and `PowerPerPerson` kinds.

The VDI snapshot has an exhaustive copy of the compliance quantity enum, so its native conversion, JSON and TypeScript contracts, and SQLite kind constraint and codecs now carry `fanPower`; the neutral choice fixture covers its SQLite round trip.

The language-neutral quantity fixture is validated by Ajv and the TypeScript parser: compliance suite 5/5, run `20261213T055541421Z-57432-insns2`. Independent VDI SQLite suite 112/112, run `20261213T055541415Z-57433-kw972h`. Rustfmt parsed the seven modified Rust sources in run `20261213T055613573Z-57842-zvgj28`; native compile/tests remain pending capacity.
