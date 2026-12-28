# Composition session dependency audit

The terminal error reference `9673bfb1` says native execution cannot find `@semio-tech/s-dev-composition` while expanding `@semio-tech/plugin-registry:session-trinity-rewriting:release`’s `@semio-tech/s-dev-composition:generate` dependency. The signed plan’s earlier success did not prove that the execution graph could resolve this edge.

Both live and retained `/Users/ueli/.l/3f08/s/repo-2` contain identical `✏️s/🧑‍💻dev/📋️project.json` (SHA-256 `4b2f57d38e0f2cdfcd5445d9072ea9ce923448724b2d4319d6e1496b1883d209`). It declares exactly that project name and root, with a `generate` target invoking `repo ./🧩️catalog/📣️publication/📜️script.ts generate`; the invoked script is present and identical in both (`07cb7f41af34e4f3cf807629b0a13aeac77bddcea1cc094c842cb45f57dd1861`). Both copies of the catalog build provider are identical (`691e9944056b3e9c1ddd07c0e01d0154b716d3aedeffbcffeac79cd6fd88a3d6`) and declare that project, root and generate target.

`playgroundSessionTargets` in `graph/📥️inference/🎮️playground-targets/🟨️.mjs` derives each session’s `dependsOn` directly from its catalog provider’s project and generate target. The two examined package.json locations under that project are absent in both trees, but it has an explicit authored project declaration; the observed error does not establish that either package manifest is required.

The available evidence therefore points toward project admission, selection or execution-graph projection rather than an absent or renamed authored project. It does not identify which graph phase omitted the owner, or prove that all transitive generation inputs exist. No build or source edit was made.
