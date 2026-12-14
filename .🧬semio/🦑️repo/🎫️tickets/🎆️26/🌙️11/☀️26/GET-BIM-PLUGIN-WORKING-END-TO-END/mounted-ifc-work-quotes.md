# Mounted IFC Work Quotes

The 64-unit cap is the BIM model-export tool contract, not a universal framework cap. Editor io-and-retained-commands line 45 selects MOUNTED_WORK_UNITS for model_export, with constant 64; other tools select 1. Retained-command full-operation lines 615–619 loans min(parent remaining fuel, admitted contract max), so parent authority can be lower. The editor original IFC loops use MOUNTED_WORK_UNITS within that loan; no independent larger model-IFC batch slice was found. Other framework BatchDriveConfig uses its admitted tool contract and does not establish amplification of the parent loan.

In the exact staged IFC writers, some necessary atomic gates exceed 64 before opening: basement-contour point_work_step starts at 400 and profile frontier at 432; swept-body, Ground outer trim, Ground axis and curved-wall-circle contain 512-unit charges. Opening body has a 512-unit charge, opening axis quote and scan exceed 64, and output/fill nest those checks. These are source-level lower bounds, not runtime test results, and this review did not establish every cold stage bound.

Stepwise funded cursors or an explicitly designed contract change are necessary for these gates. No arbitrary budget or successful mounted execution is inferred. No build was run.
