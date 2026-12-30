# BEM Energy Pages release paths

The [Energy release ticket](../../../🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/release-20261229-progress.md) owns the managed component build, release assembly and browser check scripts. This ticket provides the short output directory for its verified Pages release.

The candidate is `🗑️generated/c`. Play uses its adjacent `c.partial` directory. The staging script creates `.stage-` followed by six generated characters below the candidate during installation, then removes it after successful staging. The existing Pages checkout is `/Users/ueli/Documents/bem.semio-tech.com`; it and this ticket share a physical filesystem.

The existing release's longest retained file is 145 UTF-16 units relative to the site. The probe in `20261229T150038511Z-68481-c9m3ym` measured 237 units in the candidate, 245 under the partial export, 251 under staging scratch and 186 in the Pages checkout. The longer parent ticket route measured up to 272 units. Recheck the new active trees when the owned browser bundle is available and again after export. Keep the current Pages files untouched until browser acceptance and the predecessor transition pass.

At 15:01 UTC the synthetic staging smoke passed in `20261229T150144370Z-70446-9n9iu2`. It checked receipt and descriptor refusal, channel mismatch, rollback and immutable history preservation. It created no candidate or Pages release.

Use a fresh work folder under `🗑️generated` for the open-tab upgrade replay. The actual staging command takes both the candidate browser receipt and that replay's `upgrade-acceptance.json` before the component descriptor paths. The two receipts bind the candidate and the exact installed-to-candidate transition. The isolated smoke passed with both receipts in `20261229T164559351Z-36057-vtuhu7`. The real installed site still had the previous entrypoints and `c` still had no candidate at `20261229T165056197Z-46602-1wxj38`.
