# Manga animals, chunk 32

The table records schema and runtime validation, geometry counts and maximum envelope differences across views or axes. Clip samples use 0.35 seconds. See the visual review beneath the table.

| Figure | Scale | Shapes (side/front/plan) | Solids | 2D envelope | 3D envelope | Rest silhouette bounds |
|---|---:|---|---:|---:|---:|---:|
| red-squirrel | 1:50 | 32/32/32 | 32 | 2.8% | 2.0% | 0.0% |
| red-squirrel | 1:100 | 31/31/31 | 31 | 2.7% | 1.5% | 0.0% |
| red-squirrel | 1:200 | volume only | 27 | — | 1.6% | — |
| red-squirrel | 1:500 | volume only | 26 | — | 1.9% | — |
| roe-deer | 1:50 | 45/45/45 | 45 | 3.3% | 0.9% | 0.2% |
| roe-deer | 1:100 | 41/41/41 | 41 | 3.4% | 0.5% | 0.1% |
| roe-deer | 1:200 | 38/38/38 | 38 | 2.3% | 1.0% | 0.1% |
| roe-deer | 1:500 | 36/36/36 | 36 | 3.4% | 1.4% | 0.1% |
| sheep | 1:50 | 58/58/58 | 58 | 1.3% | 1.0% | 0.2% |
| sheep | 1:100 | 46/46/46 | 46 | 1.7% | 1.7% | 0.0% |
| sheep | 1:200 | 39/39/39 | 39 | 1.9% | 1.9% | 0.0% |
| sheep | 1:500 | 33/33/33 | 33 | 1.8% | 1.6% | 0.0% |

## Pose and clip samples

- red-squirrel running nibble 0.35 s
- roe-deer grazing walk-cycle 0.35 s
- sheep grazing walk-cycle 0.35 s

The folded squirrel brush, planted hind feet and lifted forepaws remain visible in sitting and nibbling, with the body stretched in its running pose. The roe buck lowers its antlers and muzzle together to graze and the ewe’s fleece stays on the barrel during its walking clip. Both coarser squirrel volumes were checked separately after revising the tail width.

## Assets

- **red-squirrel**. A tuft-eared squirrel balances on long hind feet beneath a six-jointed brush. Default pose `sitting-eating`.
- **roe-deer**. A roe buck carries forked antlers above broad ears, a white rump patch and long narrow cannon bones. Default pose `alert`.
- **sheep**. A full fleece hangs in scallops above thin legs, a short dock and a narrow dark face. Default pose `standing-resting`.
