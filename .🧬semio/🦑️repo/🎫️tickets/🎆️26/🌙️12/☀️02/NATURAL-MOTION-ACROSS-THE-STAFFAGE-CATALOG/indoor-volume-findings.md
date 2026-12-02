# Indoor volleyball right-hand solids

Asset `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/volleyball-player/🔣️.json`. The current native validator found 14 failures of `volumes-feature`, all in the 1:200 body.

| JSON path beneath asset | Solid | Measured minimum dimension (mm) | Required minimum (mm) |
|---|---|---:|---:|
| `volumes.200.body[26]` | `finger-1-r` | 20.044 | 30 |
| `volumes.200.body[27]` | `finger-1-mid-r` | 18.568 | 30 |
| `volumes.200.body[28]` | `finger-1-tip-r` | 16.880 | 30 |
| `volumes.200.body[29]` | `finger-2-r` | 20.044 | 30 |
| `volumes.200.body[30]` | `finger-2-mid-r` | 18.568 | 30 |
| `volumes.200.body[31]` | `finger-2-tip-r` | 16.880 | 30 |
| `volumes.200.body[32]` | `finger-3-r` | 20.044 | 30 |
| `volumes.200.body[33]` | `finger-3-mid-r` | 18.568 | 30 |
| `volumes.200.body[34]` | `finger-3-tip-r` | 16.880 | 30 |
| `volumes.200.body[35]` | `finger-4-r` | 20.044 | 30 |
| `volumes.200.body[36]` | `finger-4-mid-r` | 18.568 | 30 |
| `volumes.200.body[37]` | `finger-4-tip-r` | 16.880 | 30 |
| `volumes.200.body[38]` | `thumb-r` | 27.428 | 30 |
| `volumes.200.body[39]` | `thumb-tip-r` | 21.098 | 30 |

## Provenance

Read-only inspection of local HEAD `a849835cc0c7cc2d9bd40783d9a7870efcf8120f` found no path containing `volleyball` in its recursive tree. The history query across all local refs for `**/volleyball-player/**` also returned no commits. The motion baseline captures clip samples only. These sources cannot establish whether the dimensions predate the goal. The nine indoor gait edits changed clip keys and their contact metadata. No edit in that batch touched the volume definitions.

## Corrected coarse volume

The neutral 1:200 right-hand volume now uses the nine closed loft sections already authored for its three drawing views. It mirrors the left hand and retains the wrist-to-fingertip envelope in one mass, as the scale decision specifies. The existing hand-skin thermal binding already addresses this solid. Both detailed 1:50 hands still have the palm and 14 articulated finger/thumb parts. The strict schema and complete native semantic validator now pass with zero findings for the indoor asset.

`indoor-hand-lod.ts` checks neutral drawing/model agreement in each projection, hand extent using Three.js, thermal binding, fine-scale parts and bilateral shape structure for every style. The 1:200 styled hands use matched palms and fingertips in Aquarell and Manga lofts, Goofy ellipsoids, Retro revolutions and Futuristic extrusions. Elevation/front sheets of the overhand set show the hands approaching and reaching overhead in all six styles. Exported model wrist/finger transforms at native clip key frames agree with independently assembled Three.js matrices to 1.4e-15 across the six renditions. No style file changed.
