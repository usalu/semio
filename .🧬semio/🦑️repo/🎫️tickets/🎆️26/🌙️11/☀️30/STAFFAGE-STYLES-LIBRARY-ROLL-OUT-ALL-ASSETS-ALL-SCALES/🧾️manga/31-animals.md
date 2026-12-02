# Manga animals, chunk 31

The table records schema and runtime validation, geometry counts and maximum envelope differences across views or axes. Clip samples use 0.35 seconds. See the visual review beneath the table.

| Figure | Scale | Shapes (side/front/plan) | Solids | 2D envelope | 3D envelope | Rest silhouette bounds |
|---|---:|---|---:|---:|---:|---:|
| labrador-dog | 1:50 | 39/39/39 | 39 | 0.3% | 1.2% | 0.8% |
| labrador-dog | 1:100 | 37/37/37 | 37 | 0.5% | 1.0% | 0.4% |
| labrador-dog | 1:200 | 34/34/34 | 34 | 0.4% | 0.4% | 0.0% |
| labrador-dog | 1:500 | 31/31/31 | 31 | 0.5% | 1.0% | 0.0% |
| mallard-duck | 1:50 | 40/40/40 | 40 | 1.9% | 0.7% | 0.4% |
| mallard-duck | 1:100 | 32/32/32 | 32 | 1.9% | 0.3% | 0.0% |
| mallard-duck | 1:200 | 26/26/26 | 26 | 2.7% | 0.2% | 0.0% |
| mallard-duck | 1:500 | volume only | 24 | — | 1.8% | — |
| pig | 1:50 | 42/42/42 | 42 | 1.2% | 1.0% | 0.5% |
| pig | 1:100 | 35/35/35 | 35 | 1.7% | 0.6% | 0.0% |
| pig | 1:200 | 33/33/33 | 33 | 1.4% | 1.4% | 0.0% |
| pig | 1:500 | 29/29/29 | 29 | 1.3% | 1.3% | 0.0% |
| pigeon | 1:50 | 49/49/49 | 49 | 0.5% | 0.5% | 0.0% |
| pigeon | 1:100 | 39/39/39 | 39 | 1.5% | 1.5% | 0.0% |
| pigeon | 1:200 | 28/28/28 | 28 | 1.9% | 1.9% | 0.0% |
| pigeon | 1:500 | volume only | 24 | — | 0.4% | — |
| red-fox | 1:50 | 35/35/35 | 35 | 0.1% | 0.3% | 0.3% |
| red-fox | 1:100 | 34/34/34 | 34 | 0.4% | 0.4% | 0.0% |
| red-fox | 1:200 | 33/33/33 | 33 | 1.5% | 1.7% | 0.0% |
| red-fox | 1:500 | volume only | 30 | — | 0.7% | — |

## Pose and clip samples

- labrador-dog sitting-waiting walk-cycle 0.35 s
- mallard-duck swimming waddle 0.35 s
- pig rooting walk-cycle 0.35 s
- pigeon wings-half-open walk-cycle 0.35 s
- red-fox mousing-crouch trot-cycle 0.35 s

The default views retain the Labrador’s hanging ears, mallard’s flat bill, pig’s short trotters and snout, pigeon’s wing bars, and white-tipped fox brush. I inspected the sitting dog, swimming duck, rooting pig, pigeon with half-open wings, crouching fox, and each animated gait. Each body-only 1:500 entry also received an independent volume check.

## Assets

- **labrador-dog**. A broad-headed retriever has pendant ears, sturdy feet and a thick otter tail. Default pose `standing-alert`.
- **mallard-duck**. Dark drake head and white neck ring stand above the chestnut breast and broad webbed feet. Default pose `standing`.
- **pig**. A heavy pear-shaped pig has pricked ears, a round snout disc and curled tail. Default pose `standing-pig`.
- **pigeon**. Two dark wing bars cross folded coverts beneath a pigeon’s rounded breast and small waxy cere. Default pose `standing-alert`.
- **red-fox**. A white-tipped brush balances pointed ears and a wedge-shaped muzzle over dark stockings. Default pose `standing-alert`.
