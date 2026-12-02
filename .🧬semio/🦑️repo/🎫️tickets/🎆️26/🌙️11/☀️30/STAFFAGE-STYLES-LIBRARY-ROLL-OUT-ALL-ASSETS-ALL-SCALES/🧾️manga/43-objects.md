# Manga objects, chunk 43

The table records schema and runtime validation, geometry counts and maximum envelope differences across views or axes. Clip samples use 0.35 seconds. See the visual review beneath the table.

| Figure | Scale | Shapes (side/front/plan) | Solids | 2D envelope | 3D envelope | Rest silhouette bounds |
|---|---:|---|---:|---:|---:|---:|
| stepladder | 1:50 | 21/21/21 | 21 | 0.1% | 0.1% | 0.0% |
| stepladder | 1:100 | 20/20/20 | 20 | 0.1% | 0.1% | 0.0% |
| stepladder | 1:200 | 18/18/18 | 18 | 0.6% | 0.6% | 0.0% |
| stepladder | 1:500 | 14/14/14 | 14 | 0.6% | 0.6% | 0.0% |
| storage-crate-stack | 1:50 | 95/95/95 | 95 | 0.0% | 0.0% | 0.0% |
| storage-crate-stack | 1:100 | 75/75/75 | 75 | 0.0% | 0.0% | 0.0% |
| storage-crate-stack | 1:200 | 55/55/55 | 55 | 0.0% | 0.0% | 0.0% |
| storage-crate-stack | 1:500 | 45/45/45 | 45 | 0.0% | 0.0% | 0.0% |
| tealight | 1:50 | 7/7/7 | 7 | 0.0% | 0.0% | 0.0% |
| tealight | 1:100 | 6/6/6 | 6 | 0.0% | 0.0% | 0.0% |
| tealight | 1:200 | 5/5/5 | 5 | 0.0% | 0.0% | 0.0% |
| tealight | 1:500 | volume only | 5 | — | 0.0% | — |
| used-accordion | 1:50 | 198/198/198 | 198 | 0.1% | 0.1% | 0.1% |
| used-accordion | 1:100 | 85/85/85 | 85 | 0.3% | 0.3% | 0.1% |
| used-accordion | 1:200 | 51/51/51 | 51 | 0.3% | 0.3% | 0.1% |
| used-accordion | 1:500 | volume only | 33 | — | 0.3% | — |
| used-baby-grand-piano | 1:50 | 131/131/131 | 131 | 0.0% | 2.4% | 2.4% |
| used-baby-grand-piano | 1:100 | 82/82/82 | 82 | 0.0% | 2.4% | 2.4% |
| used-baby-grand-piano | 1:200 | 53/53/53 | 53 | 1.9% | 2.4% | 2.4% |
| used-baby-grand-piano | 1:500 | 41/41/41 | 41 | 1.9% | 2.4% | 2.4% |

## Pose and clip samples

- stepladder open-in-use climb-and-work 0.35 s
- storage-crate-stack half unload-stack 0.35 s
- tealight lit flicker 0.35 s
- used-accordion case-closed carry 0.35 s
- used-baby-grand-piano carried carry 0.35 s

The movable stepladder and crate stack retain their support outlines in the alternate pose. Both 1:500 digital-only bodies passed. In the played accordion, overlapping card sleeves span the pulling bellows. For the baby grand, the forward key shelf clears the cabinet, the grouped strings cross the soundboard under the open lid, and the pedal lyre has a top mount. The additional 1:50 played and lid-raising views at 1.75 s use opposite 55-degree cameras, where the full keyboard and pedal assembly are visible.

## Assets

- **stepladder**. Five ribbed aluminium steps climb to a locking platform between splayed frames. Default pose `open-empty`.
- **storage-crate-stack**. Five tapered plastic crates have dark handholds and raised stacking lips. Default pose `high`.
- **tealight**. A tapered flame rises from a dark wick above the shallow aluminium wax cup. Default pose `lit`.
- **used-accordion**. Four expandable bellows connect a piano keyboard to a bass-button board in its open hard case. Default pose `stored`.
- **used-baby-grand-piano**. A curved black grand lies strapped on its spine, with its keyboard, folded lid, detachable legs and pedal lyre. Default pose `stored`.
