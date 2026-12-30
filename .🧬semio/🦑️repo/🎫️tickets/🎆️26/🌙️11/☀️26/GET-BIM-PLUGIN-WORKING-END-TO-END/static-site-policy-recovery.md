# Static site policy and local-site fixtures

## Pack fixture reconciliation

The newer live pack test unconditionally writes the primer and contains a transient edit/revert branch. Authenticated g1-m18 and g1-m21 receipts `20261228T145435116Z-66369-2agbx9` and `20261228T145453999Z-67326-ed0hg6` had the older importer, so their fixture was not treated as an exact newer cohort. Added the primer to the neutral inventory and a transient rejection vector. The test independently hashes the original, modified and restored bytes, proving the middle content differs and the final bytes match the original while the packer still rejects the mutation. Runtime enforcement was unchanged.

The original focused run `20261228T145339181Z-64236-7d2ikg` had two inventory failures. The same three suites after reconciliation, `20261228T145534922Z-69014-cpieej`, passed 47 tests and 379 assertions.

Recovered `🌐️static-site/📐️policy/🟦️.ts` create-only from g1-m18 receipt `20261228T145257830Z-62666-mcqwpv` (SHA-256 `f1de881de4c94bb17dbb1e5d7a2d42c5895c815f4486a69bb04eba7cd6d700c3`); both live pack and routes importers matched that donor. Recovered `🧪️tests/🔣️local-site.json` and `🔣️live-original.json` from g1-m21 receipt `20261228T145227398Z-61439-2z2kkf` (SHA-256 `25fe42eff81c0d1de24e78b854c55991eb7dcc9224fdb54eb95b5a79d99cca76` and `36c45b59bb57fab6a479bfeeb8fa43dffae1aa3d680e9e08ccd7b2791219c601`); its local-site test importer matched live.

Focused Bun run `20261228T145339181Z-64236-7d2ikg` had 44 passes and two pack failures; all publication and local-site cases passed. The two failures are a separate existing fixture mismatch: `artifact-source.json` omits `a/00-primer.js`, which the live test always creates, so exact source inventory correctly refuses unchanged and edited cases. The test also supports a transient mutation that the fixture does not enumerate. No change was made to that separately owned fixture. Initial invocation `20261228T145329347Z-63888-ekmted` was refused before execution because its paths lacked the required `./` prefix.
