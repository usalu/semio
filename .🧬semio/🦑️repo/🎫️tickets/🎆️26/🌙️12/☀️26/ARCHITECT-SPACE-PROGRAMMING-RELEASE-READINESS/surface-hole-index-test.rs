use std::collections::BTreeMap;
#[derive(Clone, Copy, Debug, PartialEq)]
struct Point { x: f64, y: f64 }
impl Point { fn new(x: f64, y: f64) -> Self { Self { x, y } } }
mod projection { use super::Point; pub fn lonlat_to_world(x: f64, y: f64) -> Point { Point::new(x * 2.0 + 1.0, y * 3.0 - 1.0) } }
struct MapOverlayFeature { id: String, coordinates: Vec<[f64; 2]>, holes: Vec<Vec<[f64; 2]>> }
struct MapOverlayTables { layers: BTreeMap<String, BTreeMap<String, MapOverlayFeature>> }
#[path = "../../../../../../../🧰️framework/🔨️modules/🗺️surface/🗺️tiled-map/🧮️model/📍️spatial-index/🦀️.rs"] mod index;
#[test]
fn indexed_polygon_retains_each_projected_hole() {
 let feature = MapOverlayFeature { id: "zone".into(), coordinates: vec![[0.0,0.0],[10.0,0.0],[10.0,10.0],[0.0,10.0]], holes: vec![vec![[2.0,2.0],[4.0,2.0],[4.0,4.0],[2.0,4.0]], vec![[6.0,6.0],[8.0,6.0],[8.0,8.0],[6.0,8.0]]] };
 let tables = MapOverlayTables { layers: BTreeMap::from([("zones".into(), BTreeMap::from([("zone".into(), feature)]))]) };
 let index = index::OverlayIndex::build(&tables);
 let result = index.candidates("zones", index::WorldBounds::of([Point::new(1.0,-1.0), Point::new(21.0,29.0)]));
 assert_eq!(result.len(), 1);
 assert_eq!(result[0].world, vec![Point::new(1.0,-1.0),Point::new(21.0,-1.0),Point::new(21.0,29.0),Point::new(1.0,29.0)]);
 assert_eq!(result[0].holes, vec![vec![Point::new(5.0,5.0),Point::new(9.0,5.0),Point::new(9.0,11.0),Point::new(5.0,11.0)],vec![Point::new(13.0,17.0),Point::new(17.0,17.0),Point::new(17.0,23.0),Point::new(13.0,23.0)]]);
}
