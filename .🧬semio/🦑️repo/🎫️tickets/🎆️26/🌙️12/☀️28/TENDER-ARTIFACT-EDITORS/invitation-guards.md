# Invitation pricing guards

The native GAEB decoder refuses an X83 invitation when its Award contains a GAEB-namespace UP, UPAvg, UPFrom, UPTo, IT, VAT or Totals element. It checks element presence before projecting positions and totals, so empty and zero-valued pricing elements also fail. Foreign-namespace lookalikes do not trip the guard. X80 and X81 retain their existing optional pricing behavior.

The shared [invitation pricing fixture](../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/invitation-pricing.json) exercises each marker in AwardInfo and in a nested subdescription. It checks that an original unpriced X83 still round-trips and that foreign-namespace markers remain outside the check. The new test reproduced the missing guard before the change. All 11 standalone GAEB Rust tests passed after the change. No Hub component rebuild was needed for this codec-only change.

Both browser codec fixture tests passed for X83 and ÖNORM ONLV. The XML reader walks the full Award or LV and compares namespace and local element name. The ONLV test covers price and sum markers. The checks concern structured pricing fields. Free text still needs review before sending.
