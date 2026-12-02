# Manga furniture, chunk 33

The table records schema and runtime validation, geometry counts and maximum envelope differences across views or axes. Clip samples use 0.35 seconds. See the visual review beneath the table.

| Figure | Scale | Shapes (side/front/plan) | Solids | 2D envelope | 3D envelope | Rest silhouette bounds |
|---|---:|---|---:|---:|---:|---:|
| bar-stool | 1:50 | 40/40/40 | 40 | 1.5% | 0.3% | 1.5% |
| bar-stool | 1:100 | 33/33/33 | 33 | 1.5% | 1.3% | 1.5% |
| bar-stool | 1:200 | 22/22/22 | 22 | 1.5% | 1.3% | 1.4% |
| bar-stool | 1:500 | 20/20/20 | 20 | 0.2% | 0.2% | 1.4% |
| bookshelf | 1:50 | 66/66/66 | 66 | 0.0% | 0.0% | 0.0% |
| bookshelf | 1:100 | 46/46/46 | 46 | 0.0% | 0.1% | 0.1% |
| bookshelf | 1:200 | 27/27/27 | 27 | 0.0% | 0.0% | 0.0% |
| bookshelf | 1:500 | 16/16/16 | 16 | 0.0% | 0.0% | 0.0% |
| dining-table | 1:50 | 21/21/21 | 21 | 0.1% | 0.1% | 0.0% |
| dining-table | 1:100 | 17/17/17 | 17 | 0.1% | 0.1% | 0.0% |
| dining-table | 1:200 | 14/14/14 | 14 | 0.0% | 0.0% | 0.0% |
| dining-table | 1:500 | 13/13/13 | 13 | 0.0% | 0.0% | 0.0% |
| folding-deck-chair | 1:50 | 54/54/54 | 54 | 0.1% | 0.1% | 0.0% |
| folding-deck-chair | 1:100 | 30/30/30 | 30 | 0.1% | 0.1% | 0.0% |
| folding-deck-chair | 1:200 | 22/22/22 | 22 | 0.7% | 0.7% | 0.0% |
| folding-deck-chair | 1:500 | 18/18/18 | 18 | 0.7% | 0.7% | 0.0% |
| height-adjustable-desk | 1:50 | 26/26/26 | 26 | 0.4% | 0.4% | 0.0% |
| height-adjustable-desk | 1:100 | 21/21/21 | 21 | 0.9% | 0.9% | 0.0% |
| height-adjustable-desk | 1:200 | 20/20/20 | 20 | 0.0% | 0.1% | 0.1% |
| height-adjustable-desk | 1:500 | 17/17/17 | 17 | 0.0% | 0.1% | 0.1% |

## Pose and clip samples

- bar-stool occupied swivel-turn 0.35 s
- bookshelf loaded load-the-shelves 0.35 s
- dining-table extended extend-table 0.35 s
- folding-deck-chair folded fold-chair 0.35 s
- height-adjustable-desk mid-height raise-and-lower 0.35 s

The stool legs and foot ring read in elevation at all four scales. The desk monitor retains its white glass within a dark bezel. The bookshelf deflects under load, the dining leaves extend and the deck chair folds flat.

## Assets

- **bar-stool**. Four bright splayed legs and a circular footrest support a revolving upholstered seat with a low crescent back. Default pose `unoccupied`.
- **bookshelf**. Five pale adjustable boards span between slim uprights, with black inner shelf edges against a recessed back. Default pose `empty`.
- **dining-table**. Two chamfered oak top halves slide apart above a stowed middle leaf and a four-legged apron. Default pose `closed`.
- **folding-deck-chair**. Scissoring beech rails support a striped canvas sling whose four panels follow the folding frame. Default pose `unfolded`.
- **height-adjustable-desk**. Telescoping T-legs lift a laminated desktop, monitor and closed laptop as one assembly. Default pose `seated-height`.
