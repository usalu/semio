# Tree Nested Provider

The existing non-sortable Tree item had two identical nested context providers: increment level, append isLastItem to ancestry, and preserve showLines, isTree, indentMultiplier and direction (default down). Sortable item and section already called a missing TreeNestedProvider. Restored that shared provider in row-alignment and migrated the two identical inline cases to it, retaining the existing nesting transition and callers.

A language-neutral JSON fixture checks two nested levels and inherited fields through React server rendering. The targeted test failed first on the missing export in run 20261213T060604622Z-99744-rg6tfg and passed in run 20261213T060627115Z-99849-sjqutl. The same light replay had 16 passing tests and 149 assertions, but the Renderer original-media module failed loading on the next unrelated missing export, surfaceKindSceneFromLanes from Interpreter/🔌️surface-bridge/🟦️.tsx. No changes were made to that owner.
