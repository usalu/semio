# Keyboard navigation in the deployed PDF editor

On the public proof of concept, the editor opened a one-page document. Insert page made the navigation field accept pages 1–2. Filling page number 2 left the reported position at 1 of 2. Pressing Enter updated the viewer to 2 of 2 with focus still in the page field. The Object inspector still displayed Page 1. This is a deployed baseline observation and independently confirms that the navigation and inspector can diverge even when the keyboard commit succeeds.

The bilingual sealed navigation journey now exercises both Enter and Tab in the page number field and checks each step's viewer and inspector targets. Its existing saved PDF check still expects rotations only on pages two and four. Bun parsed the changed journey (`20261228T060513338Z-63454-vgd41f`), and the 25 static acceptance plan checks passed (`20261228T060508234Z-63035-dr2oyz`). No candidate browser run or deployment change occurred.
