# Manga human figures, chunk 15

The table records schema and runtime validation, geometry counts and maximum envelope differences across views or axes. Clip samples use 0.35 seconds. See the visual review beneath the table.

| Figure | Scale | Shapes (side/front/plan) | Solids | 2D envelope | 3D envelope | Rest silhouette bounds |
|---|---:|---|---:|---:|---:|---:|
| wheelchair-user | 1:50 | 177/177/177 | 177 | 0.1% | 0.1% | 0.0% |
| wheelchair-user | 1:100 | 154/154/154 | 154 | 0.6% | 0.1% | 0.0% |
| wheelchair-user | 1:200 | 131/131/131 | 131 | 0.2% | 0.2% | 0.0% |
| wheelchair-user | 1:500 | 109/109/109 | 109 | 0.5% | 0.5% | 0.0% |
| worker-carrying-box | 1:50 | 36/36/36 | 36 | 2.2% | 3.6% | 0.1% |
| worker-carrying-box | 1:100 | 35/35/35 | 35 | 1.1% | 3.9% | 0.0% |
| worker-carrying-box | 1:200 | 34/34/34 | 34 | 1.3% | 3.9% | 0.0% |
| worker-carrying-box | 1:500 | 32/32/32 | 32 | 1.9% | 3.3% | 0.0% |
| worker-with-jackhammer | 1:50 | 45/45/45 | 45 | 2.4% | 1.9% | 0.0% |
| worker-with-jackhammer | 1:100 | 42/42/42 | 42 | 1.9% | 2.0% | 0.0% |
| worker-with-jackhammer | 1:200 | 40/40/40 | 40 | 1.9% | 2.0% | 0.0% |
| worker-with-jackhammer | 1:500 | 37/37/37 | 37 | 2.0% | 1.7% | 0.0% |
| worker-with-pallet-jack | 1:50 | 60/60/60 | 60 | 0.2% | 0.1% | 0.0% |
| worker-with-pallet-jack | 1:100 | 59/59/59 | 59 | 0.2% | 0.1% | 0.0% |
| worker-with-pallet-jack | 1:200 | 53/53/53 | 53 | 0.2% | 0.1% | 0.0% |
| worker-with-pallet-jack | 1:500 | 49/49/49 | 49 | 0.2% | 0.2% | 0.0% |

## Pose and clip samples

- wheelchair-user hands-on-rims push-cycle 0.35 s
- worker-carrying-box lift-mid squat-lift 0.35 s
- worker-with-jackhammer pressing-down hammering 0.35 s
- worker-with-pallet-jack pumping pull-walk 0.35 s

The wheelchair user’s palms advance along the push rims, and the rear wheels remain open down to the four-spoke 1:500 drawing. The box follows the hands to the floor in the lifting cycle. The jackhammer chisel meets the ground in the side view. The open pallet-jack handle pivots between poses, and the wooden runners and dark wheels remain visible below the cartons.

## Figures

- **wheelchair-user**. Gloved hands push the two open spoke wheels of a manual chair. A pale fleece and dark jeans distinguish the seated body. Default pose `seated-level`.
- **worker-carrying-box**. Gloved hands hold a taped carton below a white safety helmet and the two stripes of a dark vest. Default pose `carrying-box-low`.
- **worker-with-jackhammer**. Helmet-mounted ear defenders and a striped vest sit above the breaker's T-handle, cast motor and pointed chisel. Default pose `breaking`.
- **worker-with-pallet-jack**. A capped operative pulls a pallet of wrapped cartons by the open steel tiller. Default pose `pulling`.
