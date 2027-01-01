# Native IFC face colors and opacity

R386 retains the authored `IfcStyledItem` association for every certified face of a closed AdvancedBrep. A subdivided face keeps one color across all its generated triangles. The type and reflected occurrence meshes use the same face order. Complete per-face appearance and a single body style are supported. Mixed ownership, incomplete palettes, duplicate style assignments, and unsupported forms retain explicit diagnostics. [IfcAdvancedFace](https://standards.buildingsmart.org/IFC/RELEASE/IFC4_3/HTML/lexical/IfcAdvancedFace.htm) · [IfcStyledItem](https://standards.buildingsmart.org/IFC/RELEASE/IFC4_3/HTML/lexical/IfcStyledItem.htm)

Three native cases and 24 assertions passed, including independent WebIFC reading of the original face, RGB and transparency references. The native mesh asserts actual color order on six triangles in each preview route. The strict 14-path application check also passed. The two ordinary standalone builds produced identical ten-asset packages totaling 7,070,171 bytes.

| Evidence | Receipt or digest |
| --- | --- |
| Native tests and WebIFC | `20270101T064007174Z-25528-7zq0oo` |
| Strict TypeScript | `20270101T064007157Z-25525-fo4t6m` |
| Exact source plan | `f02af84274421dcc947ea237a6202201d2069c856cffc9167eadebcbae0150a8` |
| Authenticated package | `8442bc0350044034376d64d9b3bd8e56a134845915f4e10302e7162225a57da6` |
| Package verification | `20270101T064020224Z-31653-tzbq4h` |
| Authenticated source cut | `5ec5846bd34ca05d887096495636df676891fc6a621362c26ed33100afb0cbc4` |
| Eight-path plan over R379 | `a5c358b996adf67cc33a3b89bc43ff18c168d0bfa0061e19a5940d3e3617c10d` |
| Browser verification | `20270101T064234379Z-78877-54m65z`, one case and four assertions passed |

The browser check samples the four authored hues from six orthographic directions in each view, then checks byte-exact download. Separate native tests exercise opacity.

The eight-path source reconstruction inputs were independently checked in 20270101T064505653Z-23280-w8n7dr. Strict TypeScript also checked the browser proof and reconstruction helpers in 20270101T064630530Z-39319-k3vwg7.
