use semio_s_plugin_wfc_engine_foundation::{ids::NodeId, model::ModelBuilder, topology::GraphTopologyBuilder};
use semio_s_plugin_wfc_engine_kernel::{beam::{beam_search, BeamConfig}, outcome::SolveOutcome};

fn main() {
    let mut model = ModelBuilder::new();
    let black = model.add_pattern(1.0);
    let white = model.add_pattern(1.0);
    let adjacent = model.add_relation("adjacent");
    model.allow_mirrored(adjacent, black, white);
    let model = model.compile().expect("valid authored checkerboard model");
    let mut graph = GraphTopologyBuilder::new(64);
    for y in 0..8 { for x in 0..8 {
        let i = y * 8 + x;
        for next in [if x < 7 { Some(i + 1) } else { None }, if y < 7 { Some(i + 8) } else { None }].into_iter().flatten() {
            graph.arc(NodeId::from_index(i), NodeId::from_index(next), adjacent);
            graph.arc(NodeId::from_index(next), NodeId::from_index(i), adjacent);
        }
    }}
    let graph = graph.build().expect("valid 8x8 graph");
    match beam_search(&model, &graph, BeamConfig::default(), 3, None, &[]) {
        SolveOutcome::Solved(solution) => {
            assert_eq!(solution.assignment.len(), 64);
            for row in solution.assignment.chunks(8) {
                for pattern in row { print!("{}", if *pattern == black { "■ " } else if *pattern == white { "□ " } else { panic!("unexpected tile") }); }
                println!();
            }
        }
        result => { eprintln!("No solution found: {result:?}"); std::process::exit(1); }
    }
}
