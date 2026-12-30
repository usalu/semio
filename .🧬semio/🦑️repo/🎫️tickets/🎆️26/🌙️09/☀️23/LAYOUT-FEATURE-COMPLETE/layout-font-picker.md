# Inspector font picker

Paragraph and character style controls now offer the font families Layout can shape. Character styles also offer localized inheritance. An imported family remains visible as the current value until the user selects a replacement. Preflight continues to report when that requested family is unavailable.

The picker and shaping use the same catalog order. OpenType.js independently inspected the bundled faces. The old inspector had no selectors in `20261228T075426800Z-63969-vckbgo`. Ten English and German option cases passed in `20261228T075504377Z-65402-e06xyb`. The related font and coverage checks passed in `20261228T075504362Z-65403-rbtwr9`. The mounted inspector test checks the actual select nodes in both styles. Its native run and release inclusion are pending.
