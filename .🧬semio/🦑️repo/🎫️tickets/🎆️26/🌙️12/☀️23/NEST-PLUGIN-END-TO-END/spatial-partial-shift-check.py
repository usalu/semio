from pathlib import Path
import sqlite3
fixture = Path("✏️s/🔌️plugins/🪺️nest/⚙️engine/🧊️spatial/🎛️nester/🧪️tests/🧫️fixtures/partial-shift.txt")
site_count, slice_count, partial_count = map(int, fixture.read_text().split())
with sqlite3.connect(":memory:") as db:
    assert db.execute("select (? - 1) / ?", (site_count, slice_count)).fetchone()[0] == partial_count
    assert db.execute("select max(0, min(2.0, 2.5) - max(1.0, 1.5))").fetchone()[0] == 0.5
base = (Path(__file__).parent / "spatial-overlap-diagnostic.py").read_text()
a = base.index("fn main(){")
b = base.index("\n}\n\x27\x27\x27.replace", a) + 2
main = r"""fn main(){
 let input=SpatialProblem{parts:vec![SpatialPart::new(SpatialShape::Box{size:[1.,1.,1.]},2)],containers:vec![SpatialContainer::new(ContainerShape::Box{size:[10.,10.,10.]},1)],rules:SpatialRules::default()};
 let mut context=load::Context::new(model::Model::new(input));context.boxes=false;
 let solid=context.solid(0,0).clone();
 let bodies:Vec<_>=(0..2).map(|i|rules::Body{instance:InstanceId::new(0,i),stock:StockId::new(0,0),rotation:math::IDENTITY,position:[1.+0.5*f64::from(i),1.,1.],solid:Arc::clone(&solid)}).collect();
 let mut squeeze=squeeze::Squeeze{bodies,weights:BTreeMap::new(),ceiling:8.,moves:0,shift:Some(squeeze::Shift{index:0,sites:vec![[4.,1.,1.];SITE_COUNT],best:(f64::INFINITY,f64::INFINITY,[0.,0.,0.])})};
 let holds=search::Holds::default();let mut rng=semio_s_plugin_nest_foundation::Rng::from_seed(1);
 let original=squeeze.overlapping(&context);assert_eq!(original.0.len(),2);let position=squeeze.bodies[0].position;
 for _ in 0..PARTIAL_COUNT{assert!(matches!(squeeze.step(&context,&holds,&mut rng),squeeze::Progress::Working));assert!(squeeze.shift.is_some());assert_eq!(squeeze.bodies[0].position,position);assert_eq!(squeeze.overlapping(&context),original);}
 assert!(matches!(squeeze.step(&context,&holds,&mut rng),squeeze::Progress::Working));assert!(squeeze.shift.is_none());assert_eq!(squeeze.bodies[0].position,[4.,1.,1.]);assert!(squeeze.overlapping(&context).0.is_empty());
 println!("partial shift holds body and overlap for two real slices; final slice invalidates it");
}"""
main = main.replace("SITE_COUNT", str(site_count)).replace("PARTIAL_COUNT", str(partial_count))
exec(compile(base[:a] + main + base[b:], str(Path(__file__)), "exec"))
