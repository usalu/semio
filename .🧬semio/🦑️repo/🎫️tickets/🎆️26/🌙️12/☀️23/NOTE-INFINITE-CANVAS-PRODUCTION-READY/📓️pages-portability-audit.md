# Pages portability: installed prototype and pending release

Read-only inventory of the current installed Pages checkout on 2026-12-28: `site-release.json` identifies prototype artifact `ee1d483a4a379b860f6b849a501811100d6ed5a9b7582118af681a7fd0e3cd04`. Its 182 managed contents have no collisions after Unicode NFC normalization plus case folding; maximum relative file path length is 108 characters. No `.map` file was present. A literal byte scan of managed JS, MJS, CSS and HTML found no `sourceMappingURL=`, `/Users/ueli/Documents/semio` or `file:///Users/` strings. This narrow scan does not prove binary WASM or other encodings contain no paths. The five root-relative HTML `src`/`href` asset paths resolve to files in the checkout. Run `20261228T081247646Z-58254-77vkia` and `20261228T081254869Z-58848-1uzv5u`. Existing independent checkout hash proof `20261228T074813756Z-95993-huh47z` is earlier; this pass did not rehash all bytes or fetch the site.

The root-relative asset references and build `base: "/"` (`🐍️build-note-site.ts:72`) deliberately assume an origin-root deployment. The installed CNAME is `note.semio-tech.com`; the checked source fits that custom-domain root, but this artifact is not portable unchanged to a GitHub Pages project subpath. The builder writes CNAME and `.nojekyll` and sets `sourcemap: false` (lines 72,82–83). Unicode path collision checks here are local comparisons, not proof of GitHub hosting normalization or URL delivery.

This establishes no corresponding facts about the pending release, which has not been built or staged. Repeat the inventory, URL resolution, case/normalization and exposure checks against its sealed output and validate actual Pages delivery after publication. No external fetch, checkout edit, build or Git mutation was made.

## GitHub repository and site size

The installed fingerprint has a 33,266,052-byte largest file (the Flow WebAssembly bundle) and 111,293,947 total managed bytes including the identity file. No individual file reaches GitHub's 50 MiB push warning or 100 MiB push block. The installed site is below the GitHub Pages 1 GB site limit. The site builder already checks each file against the GitHub block threshold. This check is for the verified local inventory. It does not measure source repository history or the pending release.

- [GitHub repository file size limits](https://docs.github.com/en/repositories/working-with-files/managing-large-files/about-large-files-on-github)
- [GitHub Pages limits](https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits)

The local largest-file check ran in 20261228T084343115Z-55956-42zzu8. The verified managed total is from 20261228T082122245Z-7442-n3auyn.

The independent checkout verifier now checks Windows-safe names and canonical collisions across every managed path prefix, measures absolute path lengths in UTF-16 code units, and checks file/site sizes. Its twelve language-neutral cases agreed with the independent Ajv and JavaScript filename oracle in 20261228T084554004Z-67887-2miajp. The earlier red run is 20261228T084508484Z-63937-eqrhnw.

The installed fingerprint passed the stricter verifier against all 183 HTTP responses in 20261228T084553998Z-67889-cqlgdm. Its longest path is 156 UTF-16 code units. The earlier length of 150 counted Unicode code points. This verifies path conventions and bytes on the current checkout. Actual Windows extraction and GitHub deployment remain unmeasured.

- [Windows file and path naming conventions](https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file)

A separate source-side path check covered 74 Ink renderer and mounted fixture paths plus 19 recent ticket inputs. The longest absolute lengths on this machine were 163 and 146 UTF-16 code units respectively (20261228T115827291Z-88690-kttz7e). The existing Pages inventory check applies the 256-unit limit to each installed path.
