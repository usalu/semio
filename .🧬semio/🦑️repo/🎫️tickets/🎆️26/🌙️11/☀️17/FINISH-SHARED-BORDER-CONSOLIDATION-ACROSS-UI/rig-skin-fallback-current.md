# Rig skin fallback

The stage publishes the typed skin, skin-limit or null notice. It validates each mesh against the current joint count and preserves its morphs while an invalid skin is disabled, without affecting sibling meshes. Texture-limit failures retain their separate notice. Attribute versions and replacements trigger revalidation, bounds rebuilding and extended texture renewal; the first influence set is synchronized with the extended table for picking and drawing.

The canonical rig-open suite passed 17 tests, including English and German notices, 4 and 12 influences, joint-count repair, in-place invalidation, retargeting and conservative bounds. The two Bun stage suites passed 26 tests with 290 assertions; those compare pose results to Three.js. TypeScript checked the stage and WorldRig sources with zero errors.
