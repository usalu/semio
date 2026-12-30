# Missing glTF Draco owner — 2026-12-27

The live glTF workspace declares the Draco crate both as a workspace member and workspace dependency. The model-snapshot manifest depends on it, and the IO implementation calls its decoder and reexports its types. The expected Draco directory and manifest are absent; no alternative Draco owner was found in the live glTF tree.

All three available retained local cuts (3fca954095c4, 5169968ef1e3, e03366e3b875) lack the exact manifest. Authorized read-only mesh requests to g1-m14 and g1-m18 also report it missing (runs 20261227T034612920Z-99957-9bzrio and 20261227T034612920Z-99956-59ayef); local Git history has no entry for the declared owner. These observations do not establish nonexistence on every possible source. No source or dependency was changed.

Subsequent mesh reads reported the exact manifest missing on g1-m01, g1-m08, g1-m21, g1-m22 and g1-server. The g1-m03 gate refused the read. The selected Norms roots later passed their closed preparation with only the two verified Hub lock edges restored. Whole-workspace follow-up still needs to resolve all its members.

## Live recheck

The Draco owner subsequently arrived live with a manifest, entry, root, four mounted modules and unit tests. It exports the decoder and five types consumed by glTF IO. The manifest SHA-256 is 69dc568964094c820911184c00f56b993ca3c4ead4e2060780e61cf02dfe7d39 and the root source SHA-256 is 6ec2b0d8d0e65df69e9a71d7289c0c53c067ac837dd38b18f4af7ecd7f95c6c3; g1-m14 reads match both, while g1-m18 still reported missing (runs 20261227T043621898Z-99120-le949p and 20261227T043621898Z-99119-ud0jcn). No TS/C++ Draco reference was found in the glTF subtree. Static presence is not compile or behavioral validation.
