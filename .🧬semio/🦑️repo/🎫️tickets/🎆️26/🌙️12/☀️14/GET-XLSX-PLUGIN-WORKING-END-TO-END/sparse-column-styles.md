# Sparse worksheet column styles

Windowed worksheet previews now resolve inherited number styles for the exact physical columns that the viewport materializes. A visible first and last column no longer fill the BTreeMap for hidden intervening columns. The shared interval traversal keeps the first style in document order on overlapping intervals and retains the contiguous range entry point for callers that need it.

The four neutral fixtures include a full-width style, a full-width hidden gap, overlapping rows of column definitions and an empty selection. The independent lxml oracle passed in `20261227T152836918Z-17859-ko6t8i`. The real projection agreed with the range-based baseline and neutral expected values in `20261227T152858010Z-20822-zxidzq`. Integrated Cargo and browser verification remain pending.
