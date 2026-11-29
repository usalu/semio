# Graph catalogue and scroll review

The graph catalogue previously opened at the pointer coordinates even when its frame extended beyond the canvas. Its visual position now follows its rendered dimensions and the graph pane size. The insertion point stays at the original graph coordinates.

The ticket’s `spotlight.cjs` mounts the production React catalogue with lightweight controls and compiles its layout utilities with Tailwind. Playwright reproduced the clipped frame before the change and verified the collapsed and expanded frame in a 300 × 128 pane. After shrinking the open pane to 190 × 92, the search field remained visible, arrow navigation scrolled to the thirtieth result and Enter selected it.

The shared table’s desktop scroll area now admits horizontal and vertical overflow. Mobile cards keep their vertical scroll area. A separate collection-index review found that a focused collection could inherit the index’s vertical offset. This finding was sent to the collections owner for correction.
