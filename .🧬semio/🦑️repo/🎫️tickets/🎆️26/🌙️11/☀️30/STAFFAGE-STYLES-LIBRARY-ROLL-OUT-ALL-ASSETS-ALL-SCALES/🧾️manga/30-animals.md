# Manga animals, chunk 30

The table records schema and runtime validation, geometry counts and maximum envelope differences across views or axes. Clip samples use 0.35 seconds. See the visual review beneath the table.

| Figure | Scale | Shapes (side/front/plan) | Solids | 2D envelope | 3D envelope | Rest silhouette bounds |
|---|---:|---|---:|---:|---:|---:|
| dairy-cow | 1:50 | 44/44/44 | 44 | 1.4% | 0.9% | 0.3% |
| dairy-cow | 1:100 | 43/43/43 | 43 | 1.4% | 0.6% | 0.5% |
| dairy-cow | 1:200 | 40/40/40 | 40 | 1.4% | 0.7% | 0.3% |
| dairy-cow | 1:500 | 36/36/36 | 36 | 0.5% | 1.1% | 0.0% |
| goat | 1:50 | 41/41/41 | 41 | 0.4% | 0.4% | 0.2% |
| goat | 1:100 | 35/35/35 | 35 | 0.4% | 0.6% | 0.3% |
| goat | 1:200 | 34/34/34 | 34 | 0.6% | 0.4% | 0.0% |
| goat | 1:500 | 31/31/31 | 31 | 1.0% | 1.0% | 0.0% |
| hedgehog | 1:50 | 65/65/65 | 65 | 4.1% | 2.2% | 0.3% |
| hedgehog | 1:100 | 33/33/33 | 33 | 3.3% | 1.5% | 0.3% |
| hedgehog | 1:200 | volume only | 29 | — | 4.4% | — |
| hedgehog | 1:500 | volume only | 17 | — | 4.4% | — |
| herring-gull | 1:50 | 51/51/51 | 51 | 2.6% | 1.2% | 0.0% |
| herring-gull | 1:100 | 35/35/35 | 35 | 4.3% | 4.3% | 0.0% |
| herring-gull | 1:200 | 31/31/31 | 31 | 3.0% | 1.0% | 0.0% |
| herring-gull | 1:500 | volume only | 26 | — | 1.3% | — |
| horse | 1:50 | 49/49/49 | 49 | 0.9% | 0.4% | 0.1% |
| horse | 1:100 | 46/46/46 | 46 | 1.6% | 0.6% | 0.0% |
| horse | 1:200 | 44/44/44 | 44 | 1.6% | 1.6% | 1.3% |
| horse | 1:500 | 37/37/37 | 37 | 1.3% | 0.5% | 0.0% |

## Pose and clip samples

- dairy-cow grazing-head-down walk-cycle 0.35 s
- goat browsing-upright walk-cycle 0.35 s
- hedgehog alert forage-walk 0.35 s
- herring-gull gliding soar 0.35 s
- horse standing-rest walk-cycle 0.35 s

The Holstein markings, udder, goat horns and beard, hedgehog quills, folded gull primaries, and horse mane and hooves distinguish the five animals in the default poses. The alternate poses and clips show the cow lowering its head, the goat browsing upright, the hedgehog foraging, the gull spreading its wings, and the horse walking. Separate volume checks cover the hedgehog at 1:200 and 1:500 and the gull at 1:500.

## Assets

- **dairy-cow**. A Holstein’s angular hips, capacious udder and ink-black patches distinguish its broad white barrel. Default pose `standing-chewing`.
- **goat**. Swept horns, a pointed beard and cloven feet give the goat its alert profile. Default pose `standing-alert`.
- **hedgehog**. A low spine dome tapers into a pale wedge face and small black nose above four short paws. Default pose `foraging`.
- **herring-gull**. Pale mantle, black-tipped primaries and a hooked beak form the standing herring gull. Default pose `standing`.
- **horse**. A warmblood’s arched neck, black mane and long diagonal face rise above slender cannon bones and dark hooves. Default pose `standing-alert`.
