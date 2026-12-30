# Dashboard Table Grouping

The column menu groups dashboard rows by a chosen column. Groups follow their first occurrence in the sorted results, and each group keeps the current row order. The grouping column can be hidden. Each group has a keyboard-operable heading with a row count, and the column options menu can expand all groups, collapse all groups, or remove grouping.

The dashboard remembers the grouping column on the same browser. Folded groups stay folded through live refreshes within the open dashboard.

The jsdom check exercises the column menu, heading toggles, hidden columns, live updates, and persistence. It compares grouped rows and their order against Lodash.
