# R295 native indexed bent sweep preview

The IFC4.3 geometry reader renders sampled surfaces for connected, untrimmed solid disks swept along native 3D indexed line and arc segments. The official reinforcing stirrup #221 and mapped type #210 now display the native bent body. The assembly can isolate its authored bar occurrences individually. The selected directrix remains a separate optional overlay. The original stirrup and assembly documents download byte for byte.

The original stirrup surface has 9,000 vertices and 17,996 triangles. Independent geometry checks confirmed the authoring envelope and mirrored winding. The source has a small self-contact between nonadjacent tube interiors, so the preview carries a localized sampled-surface finding. These triangles provide preview geometry and stay outside the Boolean solid evaluator. The bounded lane declines authored self-intersection, curved bores and trims, disconnected source indices, large miters, unstable numeric locations and excessive curve requests.

Two independent builds and the ordinary source matched the nine Pages assets, 6,643,630 bytes. The local Pages checkout inventory SHA-256 is `abb899d56623e05029d661e44c79d78f6aba3fb6685e05f2429522374e5bcc02`. The user retains commit and push.

| Evidence | Managed run |
| --- | --- |
| Source guard, six paths | `574098dcc1ce490a344464327455b88d8a11bda1ed3f1036c54eef85bd3e6fac` |
| Exact Chromium, EN and DE findings, occurrence, mapped Type, assembly, native download | `20261230T020924175Z-51119-wqvvpf` |
| Exact Chromium directrix selection, cancellation, section, visibility and native download | `20261230T021228508Z-60548-r3siqj` |
| Stock Firefox 162.0.1 exact occurrence, Type, directrix and download | `20261230T020936267Z-51772-b7ovub` |
| Ordinary bent and shared arc tests, 14 cases and 95 assertions | `20261230T021528299Z-69767-p1yf7s` |
| Independent actual reflection and metric bounds | `20261230T020918094Z-50832-01dykm`, `20261230T020935115Z-51702-qfboyk` |
| Two-build authentication and ordinary byte closure | `20261230T020901743Z-49966-d2p36u`, `20261230T021538667Z-70168-jb21wj` |
| Pages stage and separate byte audit | `20261230T021552503Z-70840-skki7r`, `20261230T021603245Z-71296-t5y29p` |
| Full regression, 343 cases and 3,240 assertions across 239 files | `20261230T021603236Z-71298-q4ti60`, `20261230T022530905Z-1834-y5zmgh` |

[Independent source and WebIFC geometry](ifc-stirrup-independent-audit.md) · [Precision and winding audit](ifc-r295-swept-independent-audit.md) · [Browser evidence](ifc-r295-stirrup-browser-audit.md) · [Assembly performance](ifc-r295-assembly-performance-audit.md)
