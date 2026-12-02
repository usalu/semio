# Manga objects, chunk 42

The table records schema and runtime validation, geometry counts and maximum envelope differences across views or axes. Clip samples use 0.35 seconds. See the visual review beneath the table.

| Figure | Scale | Shapes (side/front/plan) | Solids | 2D envelope | 3D envelope | Rest silhouette bounds |
|---|---:|---|---:|---:|---:|---:|
| market-parasol | 1:50 | 72/72/72 | 72 | 0.2% | 0.3% | 0.0% |
| market-parasol | 1:100 | 47/47/47 | 47 | 1.2% | 0.3% | 0.0% |
| market-parasol | 1:200 | 38/38/38 | 38 | 0.8% | 0.0% | 0.0% |
| market-parasol | 1:500 | 30/30/30 | 30 | 0.8% | 0.8% | 0.0% |
| patio-heater | 1:50 | 19/19/19 | 19 | 0.1% | 0.0% | 0.0% |
| patio-heater | 1:100 | 16/16/16 | 16 | 0.1% | 0.4% | 0.5% |
| patio-heater | 1:200 | 13/13/13 | 13 | 0.1% | 0.0% | 0.0% |
| patio-heater | 1:500 | 11/11/11 | 11 | 0.1% | 0.0% | 0.0% |
| playground-swing | 1:50 | 62/62/62 | 62 | 0.0% | 0.0% | 0.0% |
| playground-swing | 1:100 | 36/36/36 | 36 | 0.2% | 0.2% | 0.0% |
| playground-swing | 1:200 | 26/26/26 | 26 | 0.2% | 0.1% | 0.0% |
| playground-swing | 1:500 | 16/16/16 | 16 | 0.2% | 0.2% | 0.0% |
| retractable-bollard | 1:50 | 13/13/13 | 13 | 0.0% | 0.3% | 0.3% |
| retractable-bollard | 1:100 | 12/12/12 | 12 | 0.0% | 0.6% | 0.0% |
| retractable-bollard | 1:200 | 11/11/11 | 11 | 0.0% | 0.6% | 0.0% |
| retractable-bollard | 1:500 | 10/10/10 | 10 | 0.0% | 0.6% | 0.0% |
| shopping-trolley | 1:50 | 73/73/73 | 73 | 0.1% | 0.1% | 0.0% |
| shopping-trolley | 1:100 | 59/59/59 | 59 | 0.1% | 0.1% | 0.0% |
| shopping-trolley | 1:200 | 45/45/45 | 45 | 0.4% | 0.9% | 0.0% |
| shopping-trolley | 1:500 | 39/39/39 | 39 | 1.9% | 0.7% | 0.0% |

## Pose and clip samples

- market-parasol tilted-to-sun wind-flap 0.35 s
- patio-heater low ignite-and-warm-up 0.35 s
- playground-swing pendulum-forward pendulum-swing 0.35 s
- retractable-bollard lowered raise-and-lower 0.35 s
- shopping-trolley loaded load-groceries 0.35 s

The parasol tilts on its upper joint, the swing seat follows both chains and the bollard retracts inside its buried sleeve. Cross rails carry the trolley basket over four castors and the front grid closes the basket.

## Assets

- **market-parasol**. Eight articulated canvas gores open above a crank mast and square ballast base. Default pose `open-still`.
- **patio-heater**. A mushroom reflector crowns a perforated emitter, long mast and bottle housing. Default pose `high`.
- **playground-swing**. Two steel A-frames carry a rubber seat on two freely swinging chains. Default pose `rest`.
- **retractable-bollard**. A rising steel cylinder slides out of a sectioned sleeve beside its hydraulic pack. Default pose `raised`.
- **shopping-trolley**. A tapered wire basket and nesting gate ride above four offset castors. Default pose `empty`.
