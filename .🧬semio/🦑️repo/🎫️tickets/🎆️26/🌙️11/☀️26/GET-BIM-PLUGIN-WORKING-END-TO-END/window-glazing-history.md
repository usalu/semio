# Window Glazing Historical Rows

Both SHA-pinned captures in ground-bay-history.vectors.json were read with IfcOpenShell and agree. The existing verify-first-window-fill.py independently checks the first window source, profile, datum, depth, product and fill, including a negative width mutation.

First, o-b-light-n1: #988 point (0,.25), #989 axis2(#988,$), #990 new rectangle (.66,.36), #991 point (0,0,-.012), #992 axis3(#991,$,$), #993 extrusion(#990,#992,#522,.024). #994 Body/SweptSolid contains frame #987 and glass #993; #995 is the product shape, #996 is the window at #975, and #997 fills opening #970 with #996.

Second, o-b-light-n2: #1007 placement (#1000,#974), #1008 and #1009 new frame curves reuse the first eight frame points, #1010 is the new voided profile, #1011 frame solid reuses #951. #1012 is a new rectangle reusing axis2 #989 with .66 by .36; #1013 is a new extrusion reusing #992 and #522 at depth .024. #1014 represents frame #1011 and glass #1013; #1015 is product shape, #1016 the window and #1017 fills #1005 with #1016.

The third straight window o-b-light-s1 repeats this axis and datum reuse, with new rectangle #1032 and solid #1033. This establishes recurrence for these three historical examples only; window types and dimensions can differ, so later reuse must be established by the actual source and same-writer receipts. No build was run.
