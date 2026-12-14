# BIM PDF Dependency and Build Recovery at 05:54 UTC

## Observed failure boundary

The continuing managed Cargo run `20261212T052629376Z-5210-9uw70k` reached the previously failing BIM wall-layout crate and subsequently recorded at least 694 distinct Cargo units. Its scheduler output explicitly named `semio_s_artifact_stdio_pdf` as the unit waiting for an additional 3,830 MiB, from a 2,045 MiB initial allowance to an estimated 5,875 MiB. This estimate is the admission forecast. The run did not measure that peak by executing the blocked unit.

The full PDF façade was waiting for more than thirteen minutes under sustained warning pressure. The existing version-specific `semio-s-artifact-stdio-pdf-schema-4` package appeared earlier in the actual Cargo log, before the façade got stuck, in `20261212T054937372Z-27265-rjunp2`. The current modified stage removes the façade from this BIM dependency graph. The version-owned APIs compile in a separate unit from the façade.

The prior live build was cancelled through its owned terminal only after verifying the replacement. Both the outer and inner recorded status 130, and the 2,045 MiB grant and 3,830 MiB request disappeared. The exact VH source and shared overlay cache were retained. No daemon or unrelated build was stopped.

## Replacement source

WG repoints the BIM sheet exporter and both test owners to the existing PDF 1.7 schema owner. The new dependency exposes the same `DocumentStream`, encode options, font/text types, native PDF resources and decoder used by the prior imports. The Stdio PDF artifact's own declarations and registration are unchanged by this dependency edit. The rooted PDF mirror imports were inspected directly in `20261212T055306271Z-30246-5y8rcc`.

An independent TOML and lock dependency traversal reaches all 257 BIM workspace packages and 1,020 locked packages after the change. It excludes the façade and 18 packages reachable only through it, and independently checks the exact three staged dependency declarations, the resolved PDF 1.7 package path, and the lockfile. Run `20261212T055351189Z-30767-lcu9l3` passed. The staged Rust paths parsed in `20261212T055218695Z-29604-k4fkfc`. Cargo resolution and Rust compilation remain to be verified.

The updated WI stage combines the checked 52-file VH baseline with this dependency cut into 60 exact paths. Its inventory SHA-256 is `ce7a52b8c057f28255ee69848ef6664a17de9a218cec5c3040bde49bd03c991a`. Run `20261212T055245978Z-29950-ukj76k` rehashed every input and retained both stages while placing WI at the reusable overlay path. The earlier VH stage is still intact separately.

The existing test fixtures exercise PDF rendering, decode and editor sheet download. Their imports were repointed without replacing those tests. A fresh WI check, those tests, the actual browser download, paired exports, native graphics and registered Stdio acceptance remain open.

## Resource status and separate Stdio owner

After cancellation, local effective headroom remained negative with warning pressure and Warden holding new work. No old build reservations or waiters remained. The fleet still reported zero ready workers. No heavy successor or cache cleanup was started under that pressure.

The separate WH stage divides the Stdio artifact's PDF 1.4 and 1.7 codec instantiations between version owners without changing the registered factory IDs or dialect order. Its source inventory was checked with language-neutral data and lock normalization is in progress. This is separate from the BIM dependency cut and has no measured compiler memory or native runtime result. [PDF owner split](pdf-codec-owner-split-wh.md)

The cold IFC writer still needs a funded immutable lease over the derived Part-21 row, before a builder row can be carried across turns. The existing paged byte owner cannot issue that source authority itself. [Retained row boundary](ifc-retained-row-source-boundary.md)

An independent source audit confirmed the declared PDF 1.7 direct imports and all three rewritten dependency/feature declarations. It found an inherited optional testkit edge that appears in the PDF schema manifest and was absent from the schema package lock entry before and after the BIM cut. Cargo resolution is required to settle that feature-dependent edge. The WH offline lock run remained active during the last resource sample. The local Warden still held the machine under warning pressure, so WI Cargo verification remained unstarted.
