# 🌍️ Volleyball Publication Audit

The open product issue specifies `https://volleyball.semio-tech.com/` as the website address. Its current issue discussion contains no additional publication instructions. [Volleyball website issue](https://github.com/usalu/semio/issues/2817)

The hostname returned no A, AAAA or CNAME data on December 1, 2026. The zone lists `docks18.rzone.de` and `shades15.rzone.de` as nameservers. STRATO documents its customer control panel as the place to set a subdomain CNAME. The available browser opened the signed-out customer login. Connector discovery found no STRATO DNS connection. [STRATO DNS documentation](https://www.strato.de/faq/domains/wie-kann-ich-bei-strato-meine-dns-eintraege-verwalten/)

The semio apex is already serving the semio homepage. The checked-in Pages workflow serves the architecture course under its own domain. The connected Sites inventory contains an earlier separate volleyball trainer and has no site configured for this repository or hostname. [Semio homepage](https://semio-tech.com/)

Public launch remains dependent on a production static host and authenticated access to the volleyball subdomain's DNS. Keep the issue open until the staged release is served at the specified hostname with valid HTTPS and passes the browser journeys there.

## Release export

`repo run @teaching/volleyball-site:stage-release:release` now validates the release build and stages its public files in the package's `dist/release/site`. The stage preserves the previous export when validation or preparation fails. [Release staging details](📦️release.md)

The current Vite release and the staged copy matched byte for byte across 93 public files. All six staging tests and all eight Chromium journeys against the exported directory passed. The site TypeScript check passed. The repo graph and execution controller stalled, so these checks used the repository tool registry and the pinned native Node fallback.

## Launch recheck

The third consecutive launch check again found no A, AAAA or CNAME data. A direct HTTPS request failed at DNS resolution. The checkout still has the release staging target and no volleyball hosting configuration. The connected Sites inventory and the product issue showed no new deployment path. Public HTTPS verification remains pending and the repository ticket stays open.

## Sites hosting

Registered a new owner-private Sites project for the repository release with ID `appgprj_6b0e1ce4838481919ea96e4e1290544b`. Its generated origin is `https://semio-volleyball.atomicjuniper.chatgpt.site`. The Sites custom-domain API requires a successful publication before it can return DNS records for `volleyball.semio-tech.com`.

The first owner-only publication succeeded at [Semio Volleyball](https://semio-volleyball.atomicjuniper.chatgpt.site) (`appgdep_6b0e1d8edef881918b74c4f271402501`). The generated Sites origin is available to the owner. The requested custom domain is registered with the host and awaits registrar validation (`appgdom_6b0e1da7cf048191af777d4510d3a2fe`).

Add these records in the STRATO zone for `semio-tech.com`.

| Type | Name | Value |
| --- | --- | --- |
| CNAME | volleyball.semio-tech.com | `custom-domains.chatgpt.site.` |
| TXT | _openai-site-verification.volleyball.semio-tech.com | `openai-site-verification=xiE3ILT4iH51wTS9ZXRY1_q2EpssPJfNeKRDgeWZWUA` |
| TXT | _cf-custom-hostname.volleyball.semio-tech.com | `51237f6f-fdd1-41ee-8c70-7dd114e05463` |

Refresh the custom-domain status after the records propagate. Public launch still requires the live release, an active custom domain with valid HTTPS, and browser journeys on that hostname.

## Simulation and teaching changes

The independent floor-path sweep was repeated after the underhand serve and directed techniques landed. Across 1,056 scenarios, the minimum center separation was 0.730 m during live play and 1.006 m during transitions. Peak horizontal speed was 5.98 m/s and peak acceleration was 34.80 m/s². The domain suite passed 333 tests. The release browser journey confirmed that the serving team rule opens a serving setup and that the positional fault does not offer a simulator link.

- [Cut-shot approach and motion verification](📝️cut-shot-approach.md)
- [Underhand serve and beach pokey verification](UNDERHAND-SERVE.md)
- [Line, cross-court, quick, and high-outside trajectories](📝️directed-techniques.md)
- [Paired read and swing block demonstrations](double-blocks.md)
- [Rule links and serving setup](📝️rule-link-audit.md)

STRATO showed its signed-out customer login. Local DNS queries found neither the custom-domain target nor either verification TXT record. The Sites origin returned the expected owner-only sign-in gate on a signed-out browser.

## Owner-only release 2

Sites published the verified static package at [Semio Volleyball](https://semio-volleyball.atomicjuniper.chatgpt.site). Deployment `appgdep_6b0e20ff04488191bd6574c3c573a8f4` succeeded and Sites reports live version 2. Its custom hostname is bound to the same worker and TLS status is pending registrar validation.

The staging target copied all 93 public files byte for byte from the Vite artifact. The site suite passed 526 checks, including 10 Chromium journeys against the staged package. The browser opened the corrected serving rule and played the selected underhand demo through the 3D stage. The release includes the smoothed cut-shot, rule and lesson link corrections, underhand serve, beach pokey, directed attacks and sets, and paired indoor blocks. A focused browser replay also confirmed the zone 4 court tap updates the setter’s displayed start and saves rotation 4 in the session address. The newer single-block and additional pose corrections require a subsequent build.

## Owner-only release 3

Sites confirmed live version 3 at [Semio Volleyball](https://semio-volleyball.atomicjuniper.chatgpt.site). Deployment `appgdep_6b0e24148adc819187c713dc24895912` succeeded on the worker bound to the requested hostname. Access remains owner-only. The custom hostname registration is pending and Sites reports TLS pending validation. The CNAME and both verification TXT records returned no data in the final DNS check.

The release contains all 93 validated public files. SHA-256 of their ordered paths and bytes is `4afeede687518c4319897644995d46d76c43bc0f43d8b1b75ebbb68df1dd9ff7`. The production build and both package typechecks passed. The domain suite passed 340 checks, the standalone site suite passed 518, and all 10 Chromium journeys passed against the staged files. Native semio-pinned Node completed the release checks after the repo execution queue stalled.

Release 3 includes the single-block footwork variants, the calibrated beach block rebound, the revised block-recovery clearance, the articulated indoor pokey and the grounded pancake on both courts. Swing-block demos show their distinct footwork into the shared jump asset. The local dev server returned HTTP 200 after publication. [Final movement verification](📝️movement-verification.md)

## Owner-only release 4

Sites confirmed live version 4 at [Semio Volleyball](https://semio-volleyball.atomicjuniper.chatgpt.site). Deployment `appgdep_6b0e291b2cd88191a83b1c1e396a1cad` succeeded on the worker bound to the custom hostname. The live preview is owner-only. The target hostname and TLS are still pending validation at STRATO. A fresh DNS query returned no CNAME or verification TXT data.

The release contains all 93 validated public files and both rebaked player assets with the dedicated swing clips. The SHA-256 digest of ordered paths and bytes is `657fb1eeeb0b3b9411a42156dbc8f17ebcae4d0dde6e92070a5268fcc21ac098`. Both package typechecks passed. The domain suite passed 344 tests, the site suite passed 521, and all 10 Chromium journeys passed against the staged files. The browser verified continuation from the exact score-decision frame and opened the new double swing block through its contact. The local dev server returned HTTP 200 and served the new swing code.

The fresh rally mesh sweep found no player or net-post intersections across 30,050 samples in 24 complete timelines. The separate swing-block sweep checked arm clearance and both net heights across 3,294 samples. The conventional indoor read block still intersects the undeformed ball by 4.2 mm in its contact frame. [Completion audit](📝️completion-audit.md)

## Owner-only release 5

Sites confirmed live version 5 at [Semio Volleyball](https://semio-volleyball.atomicjuniper.chatgpt.site). Deployment `appgdep_6b0e2d3566588191b3d725fbb320bf2b` succeeded on the worker bound to the custom hostname. The live preview is owner-only. Sites reports the custom hostname and TLS pending validation. The final DNS check returned no CNAME or verification TXT data.

The release contains all 93 validated public files. The SHA-256 digest of ordered paths and bytes is `e2bab688f6c24b7f85a2bc7c42ddbbf68c110fcfe61c68987bbe6f88ddd7cf10`. Both package typechecks passed. The domain suite passed 347 tests, the site suite passed 523, and all 10 Chromium journeys passed against the staged files. The dev server returned HTTP 200 and served the revised lane planner.

The selective movement correction cleared all 45 full rally traces and 16 beach changes of ends in the final pose audit. The preview and chosen result now share exactly the same ball and athlete poses through serve contact in all tested orientations. The indoor read demonstrations now use a shared calibrated contact reference with 0.032 mm residual overlap at the contact frame and positive clearance on approach and rebound. [Movement verification](📝️movement-verification.md) · [Block contact](swing-blocks.md)

## Authoritative DNS preflight

Direct, nonrecursive queries to both STRATO nameservers (`docks18.rzone.de` and `shades15.rzone.de`) returned authoritative responses with zero answers for the CNAME and both verification TXT records. Both nameservers returned the same SOA serial, `2024121525`. All three values currently required by Sites match the DNS table above. This places the launch dependency at the authoritative zone.

Version 5 remains active for the owner on the Sites origin. A signed-out HTTPS request received the expected HTTP 401 there. The exact custom hostname failed DNS resolution, and Sites still reports custom-host and TLS validation pending. The dev server returned HTTP 200.

## Production browser verification

`repo run @teaching/volleyball-site:test-production` checks the canonical HTTPS origin for HTTP 200 and the visible English and German choices before running the browser journeys. It has no build dependency and is uncached. [Verification target details](📝️production-verification.md)

The 527 site tests and all 10 artifact browser journeys passed. All four production verification regressions passed on the final helper, and the site typecheck passed. The rebuilt runtime files were byte-identical to hosted release 5 using the recorded digest across all 93 paths.

The production check was also exercised directly with Chrome and failed with `ERR_NAME_NOT_RESOLVED` at the canonical HTTPS origin before reaching the browser journeys. The repo invocation remained in source snapshot capture, so the browser evidence uses the native fallback.

## Launch blocked at STRATO

The launch check again found authoritative zero-answer responses for all three required records on both STRATO nameservers at SOA serial `2024121525`. Actual HTTPS navigation to `volleyball.semio-tech.com` fails DNS resolution. Sites confirms release 5 active for the owner and the custom-domain certificate pending validation.

The available STRATO control panel opened to its signed-out login, and the workspace has no registrar DNS connector. There is no authenticated path in this session to add the records listed above. This is the same release dependency recorded for the preceding release and production verification checks. The teaching site and verification command have already been exercised against the staged artifact. Keep this ticket open until the custom hostname passes the production browser check.
