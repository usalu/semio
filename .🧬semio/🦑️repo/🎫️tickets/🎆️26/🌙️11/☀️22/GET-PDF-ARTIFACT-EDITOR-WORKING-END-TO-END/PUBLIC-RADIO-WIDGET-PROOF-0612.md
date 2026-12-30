# Shared radio appearance names in the deployed PDF editor

The normal radio fixture has two widgets with the same /Shared appearance name and the RadiosInUnison flag disabled. Before editing, its first widget was on and second off. The deployed Object inspector showed both as selected and gave both the same label. Clicking the second row should move the on appearance to the second widget only.

The saved ordinary fixture was 1,805 bytes, SHA-256 `b54eb33fa8a522d52c3f2e570152d7229f3a53cdc5fe016e239f258262bb00c9`. Its group retained the cleared unison flag and value /Shared, but pypdf and MuPDF both read widget /AS states [/Shared, /Shared], and independent raster sampling found both marks. The companion unison fixture retained the enabled flag, both /Shared states and both marks as expected. Its 1,138-byte result has SHA-256 `6cf004e96894ae6d0e70403478aff2eb75ce9f1fd5ecb3d8415b0c9f89a777fd`.

The exact saved ordinary PDF failed the expected second-only witness, while the unison output passed (`20261228T061211642Z-746-3xtxe8`, `20261228T061235650Z-3123-akzx4x`). Current source includes explicit widget-addressed selection and distinct labels. That implementation has no newly sealed browser result.
