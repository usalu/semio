# 🥪️ street-court-house: EPS shell, larch timbers in every storey, chosen windows, one arch

Source: `../assets/street-court-house/author-street-court-house.py` (`plan.py`, `model.py`, `drawings.py`, `kernel.py`). Subject and programme are kept (see `street-court-house.md`).

## What changed

- **Shell**: every exterior wall is a 60 mm pigmented skin behind 30 mm of relief, 250 mm EPS and a 60 mm inner skin; floors, roofs, terrace and ground slab follow `shell.slab`; the two cross walls of the stair are the same shell in 200 mm. The soffit of the cantilever is the pigmented skin from outer face to outer face (EPS 410 mm above it). Every opening is lined with 30 mm of concrete. The raft on XPS became a ground slab on strip foundations (underside -0.85 m). No render, mineral wool, XPS or 200 to 250 mm concrete is left in names, texts, thermal layers or structure.
- **Corners**: each layer of a side wall is one solid from foundation to parapet and from the garden to the tip of the cantilever; the layers of the end walls stand between them, also at the set-back, where the south wall of the top storey reaches over the terrace parapet. So both skins of the bridge walls stand on their own continuation below.
- **Facade**: larch timbers 0.12 to 0.28 m wide with 0.30 to 1.00 m of light grey concrete between them, on all storeys and all sides; one row per front (street and garden timbers line up over both storeys), 80 mm of smooth concrete round openings, 0.16 m at corners and over the soffit, 0.30 m over the lawn. A timber that would straddle a jamb moves beside it. Below 1:100 only the concrete.
- **Plan**: areas unchanged. Main bath: shower 0.9 x 1.2 m, tub 1.7 m on the axis of the window below; dressing room with a seat under its window; desks and hall bench moved to their windows.
- **Drawings**: layers and timbers in plans and sections at 1:50 and 1:100; elevations show one face per side without joints; walls behind a step no longer draw to the full height.

## Windows (width x height, sill over floor, metres)

| Wall | Room | Size | Sill | Reason and axis |
|---|---|---|---|---|
| bridge east | study | 2.0 x 1.35 | 0.90 | over the desk; axis of bath and kitchen |
| bridge east | shower room | 0.8 x 0.9 | 1.35 | high over the tray; axis of the laundry |
| bridge east | main bath | 1.7 x 1.15 | 1.10 | length of the tub; axis of the shower room below |
| bridge east | main bedroom | 0.6 x 0.6 | 0.90 | morning sun across the bed; north jamb of the family room |
| both | loggia | 0.6 x 0.6 | 0.75 | beside the chair: along the street, evening sun |
| bridge west | guest room | 2.0 x 1.35 | 0.90 | garden light; axis of bedroom 3 and living |
| bridge west | stair | 0.8 x 1.8 | 0.90 over the landing | half landing, repeats the window one storey below |
| bridge west | dressing | 0.8 x 0.9 | 1.35 | over the seat between the wardrobes; axis of desk and WC |
| bridge west | main bedroom | 0.6 x 0.6 | 1.10 | side light for the vanity; axis of bedroom 4 and entrance |
| east | dining | 2.4 x 2.3 | 0 | table to the veranda |
| east | kitchen | 2.4 x 1.2 | 1.10 | over the worktop |
| east | garage | 2.4 x 0.9 | 1.40 | light on the driver's side; axis of the family room |
| east | bedroom 1 | 2.4 x 1.4 | 0.90 | bed and desk; axis of dining |
| east | bath | 2.4 x 0.9 | 1.40 | over tub and room |
| east | laundry, shower room | 0.8 x 0.9 | 1.40 | over the machines; over the tray |
| east | family room | 2.4 x 1.4 | 0.90 | play table and armchair |
| west | living (2) | 2.4 x 2.3 | 0 | evening sun on the armchairs; the reading chair |
| west | stair | 0.8 x 1.8 | 0.90 over the landing | half landing |
| west | WC | 0.8 x 0.9 | 1.40 | high |
| west | entrance | 2.4 x 1.4 | 0.90 | over the bench |
| west | bedrooms 2, 3 | 2.4 x 1.4 | 0.90 | bed; desk |
| west | bedroom 4 | 0.8 x 0.9 and 2.4 x 1.4 | 1.40, 0.90 | desk; bed |
| garden | dining, living, bedrooms 1, 2 | 3.0 x 2.3, 3.0 x 1.4 | 0, 0.90 | two axes on both storeys |
| garden, set-back | hall, guest room | 0.9 x 2.05 | 0 | doors to the terrace |
| street | garage door, entrance, family room, bedroom 4 | 2.6 x 2.3, 2.6 x 1.4 | 0, 0.90 | two axes on both storeys |

Gone: 22 windows of 0.4 m, and the windows of pantry, plant room, store room and garage shelf, which stood behind shelves. `bridge_windows` asserts posts at least as wide as the larger side of the wider neighbour, 1.0 m closed on both sides of the support, 0.6 m a side in the cantilever and chords of 0.45 m (the stair window, which stands over the closed wall below, keeps only its upper chord). `daylight` asserts net glass of a tenth of the floor in every room one lives in (least: study 12 %, kitchen 16 %; main bath 10 %) and that no furniture rises over a sill.

## Pipes

Seven equal half ellipses (CHS 114.3, 8.6 m wide, 3.64 m high) spring plumb from base plates bolted into both skins of the parapets, 2.42 m apart, with three purlins; the bottom rails of the net are gone. One bent pipe frames the gate; its leaf is a curtain of the net. The steel stair has two handrails, each one pipe that springs plumb, turns round landing or platform with bends of 0.15 m and ends plumb. `shell.pipe_faults` is asserted empty for arches and handrails at 1:50, 1:100 and 1:200.

## Mass and structure

| | before | after |
|---|---|---|
| house, total | 922.2 t | 540.4 t |
| cantilever | 69.3 t | 38.9 t |

Section of both bridge walls: 4 skins of 60 x 4050 mm, A 0.972 m², I 1.329 m⁴. Moments at the support: 776 kNm from self-weight, 508 kNm from imposed loads; bending stress 2.0 N/mm² with imposed load (1.2 under self-weight), below the mean tensile strength of C30/37 (2.9). `shell.chord` asks for 6.2 cm² per wall: 6 bars of 12 mm in the upper chord, half in each skin; named in the materials `skin` and `concrete` and in the structural assumption, in both languages.

## Proof

On the final file (md5 `616aa1284be6d40c92b37aeb308cda0e`):

`VALID file/street-court-house (file as it is): schema 0, validateAsset 0, checkVolumes 0`

Silhouette gate (drawing against body, h in metres): 1:500 elevation 0.0938, front 0.0750; 1:200 0.0225, 0.0168; 1:100 0.0150, 0.0150; 1:50 0.0019, 0.0019; plan 0.0000 at every scale: PASS four times.
The body was wrong before (elevation 0.0431 at 1:50): the sections of the handrail lofts had no rotation of their own, so the tube twisted and pinched on its straight runs after a bend, and the rail only touched the glass below it. Now every section carries its rotation along the line (`carried` in `kernel.py`), the glass sits 8 mm in a slot of the rail, and the drawing shows the corners of the pipe at full width (`band`).

## Views opened

1:50: 3D from 35, 215, 145, 325 degrees, from below and cut; every plan, section and elevation. 1:100: 3D, second floor plan, west elevation. 1:200: 3D, ground floor plan, section C, elevations north, south, east. 1:500: 3D. The 3D views are from before two last changes that touch only a cut line of the plans and a thermal label.

## What remains

- Beyond the brief's one light mesh: floor and roof between stair and glass front span 8.2 m one way and need bars of 10 mm at 100 mm in the lower skin (hand calculation, about 6 and 8 cm²/m); the structural assumption says so.
- The cleats that hold the timbers in the concrete are not modelled.
- Not opened: the other 2D drawings at 1:100 and 1:200, every 2D drawing at 1:500, the German sheets. The validator passes them.
- `goal-street-court-house.py` in the asset folder still measures the old row of small windows; the five styles of the house show the old house.
- Shared kit: not edited. Own helpers: `timbers`, `timber_ring`, `face_ring`, `bridge_windows`, `daylight`, `court_rails`, `demand`, `flush`, `Bend`, `carried`, `band`, `Part.pieces`.
