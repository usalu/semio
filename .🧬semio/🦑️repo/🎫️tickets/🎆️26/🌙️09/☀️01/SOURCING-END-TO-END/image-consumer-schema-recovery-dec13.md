# Image Consumer Schema Recovery

The public `repo tools exec --light bun` entry reproduced the live promotion refusal at `storage/🧹️whole/🟦️.ts:126` because `storageSchema.definitions.ImageConsumerProtocol.const` was absent. Its actual property access also raised a TypeError. The public entry automatically attempted normal promotion and fell back to the sealed implementation; no explicit promotion command was issued.

Restored the complete constant from authenticated retained cut `4121e15329e5`, without altering other schema definitions. Its `dependencyDirectory` feeds the existing fail-closed dependency-image quarantine check. A structured comparison confirms every restored value equals that retained authority. An independent SQLite boundary check passed three cases: `.cache/b/d` matches, a different partition and a different parent do not. This is a light source/schema verification; it is not a real image retirement or a service rollout. No storage or running owner was modified.
