# Standalone CSV invitations

The CSV schema adds a `purpose` column for invitations. Every row carries `Invitation to tender`. The usual price and project VAT input cells are blank. Position quantities, units, identifiers, grouping, descriptions and project details follow the existing Tender CSV schema. The standard header probe recognizes the invitation directly.

An untouched CSV reopens as an invitation, including project-only exports. A supplier reply needs an explicit price for every item. Supplying `0` counts as entering a price. Project VAT is optional. A supplier may enter it once or repeat an equivalent rate across rows. The reader also supports an optional `position_tax` column for item-specific VAT. Conflicting rates, partial prices, section prices and inconsistent purpose markers fail validation.

The language-neutral fixture covers an invitation, a supplier reply and the expected gross. The tests use d3-dsv to independently read exported cells and write supplier changes, including semicolon-delimited CSV. Decimal.js checks the amount calculation.
