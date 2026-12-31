# Draw crossing selection through active masks

A crossing rectangle previously tested the raw artwork after a conservative mask bounding-box check. The real authored fixture selected an object when the drag was entirely between two painted matte strips in 20261230T173903782Z-54292-utgupx, while the independent Sharp-rendered SVG had no paint inside the drag.

The TypeScript prepared query now searches for a common point of the rectangle, artwork and every ancestor matte. It checks prepared contour vertices and crossings; matte members are alternatives within one scope, while separate ancestor masks all have to pass. Curves and strokes use the scene cache's established flattening precision. Image coverage uses its prepared geometry. The query yields between intersection work and during the existing prepared point classifier, and uses the original fast path when a candidate has no mask.

The 14-case prepared query suite passed in 20261230T174225785Z-66480-m5fek4. Red-first coverage includes a strip gap, an even-odd hole, separate artwork and matte hits in one rectangle, and a positive intersection where no input vertex is shared. It also checks cancellation and rejection of a substituted scene cache before publishing an answer. Rust parity is in progress. This change addresses crossing rectangles; lasso and enclosing-region behavior have their own contracts.

At 17:42 UTC the pinned release producers and their stage, acceptance and promotion jobs were all still live. The producers had not cleared machine capacity. The current Pages manifest identifies a preview.

## Enclosing rectangles

The same resumable contour search now tests whether the visible crop lies wholly inside an enclosing rectangle. The neutral fixture covers an overstated triangular-matte extent, a painted strip outside the drag, and fully invisible paint in an even-odd hole. Sharp supplies the independent crop and bounds result. The new test reproduced the old result in 20261230T174410966Z-27000-xk5mx9 and passed with the crossing and cancellation cases in 20261230T174443306Z-44641-s4e5pe (3 tests, 54 assertions). The release source policy covers both implementations and passed in 20261230T174559171Z-90409-1jva5g. A complete run during active lasso implementation passed all 15 other cases and reproduced the new lasso regression in 20261230T174704949Z-29854-zpsg5q.
