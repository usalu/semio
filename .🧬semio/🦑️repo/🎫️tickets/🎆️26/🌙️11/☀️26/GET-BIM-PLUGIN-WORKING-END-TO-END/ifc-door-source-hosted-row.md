# Source-Bound Straight Door Ordinals

Private stage `🗑️generated/ifc-door-source-hosted-row` has manifest SHA-256 `a2f8aee66b3c01717e9e05dba89076489b5dfcc93bd38fb2add3de3cad5e2c78`, against inventory `7eb97613f512dd6bc9f16a39e58b1afb85d39610d6d319ffe42565b65e481e91`.

The existing door opening constructor already accepts arbitrary source-bound opening and host ordinals and resolves the door type by a paid indexed scan; its fill proof inherits that binding. The staged change replaces a copied hosted-index row followed by an unpaid phase mutation with a borrowed same-source row, a work charge and a separately paid phase transition. It can progress with one retained item.

The next authored door is `o-g-cellar-door` ordinal 9, hosted on `w-g-cross` ordinal 12: 0.9 × 2.1 m and host thickness 0.205 m. Syntax passed in run `20261212T203037315Z-97307-m42ugi`. Language-neutral vectors and IfcOpenShell checked it and the first door in both pinned exports, including a wrong-host case (run `20261212T203037303Z-97308-mmicmv`). No Rust compile or runtime test was performed. The later door writer must separately support reuse of the earlier fill axis and frame points.
