# Canvas local selection and inactive mattes

Local context, click, hover, path and region selection now exclude content in a scope whose alpha or luminance matte consists entirely of invisible or zero-opacity records. A retained index keyed by the immutable parsed layer array records empty scopes once per scene; a new scene receives a new index. Mixed active and inactive mattes preserve their parent content, and unmasked siblings remain selectable. This specifically handles fully inactive matte scopes; it does not add point-accurate testing of active matte geometry.

Before the change the hidden-only and zero-opacity cases failed (`20261230T172951627Z-68784-e2n1qr`). After the change, the new native host helper and session context/hover tests and the existing local-selection suite pass for alpha and luminance mattes: 21 tests, repo run `20261230T173232226Z-51126-eavvip`. The neutral fixture specifies the expected cases, and `d3-polygon` independently checks the probe geometry.
