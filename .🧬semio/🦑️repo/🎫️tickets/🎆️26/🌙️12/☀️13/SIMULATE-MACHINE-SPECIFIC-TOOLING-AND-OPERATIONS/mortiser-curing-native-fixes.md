# Mortiser and curing replay fixes

The combined native replay reported failure on overlapping curing compound and two mortiser Boolean tests. A rejected curing pass had already marked its selected input consumed and emitted no replacement. The live replay now restores that selected input on failed curing, as it already does for failed palletizing, so the existing law can observe the retained membrane.

The mortiser cutter previously projected only four kernel tolerances above the stock, matching the reported 4e-7 coedge mismatch. Its live replay and the independent closed-cavity law now use the authored validated positive approach distance above the same stock top. The cavity floor, removed-volume comparison, topology validation and near-cut classifications remain unchanged. The shared exact Boolean implementation and tolerances are unchanged.

These changes have not been retested natively; the physical-clearance explanation is a targeted hypothesis until both kernel and replay laws pass.
