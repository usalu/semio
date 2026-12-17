#[path = "🗑️generated/trace-raster-dependency-node.rs"]
mod scope;

use scope::{RasterDependencyNode, RasterNodeKind};
use std::io::{self, Read};

fn main() {
    let mut fixture = String::new();
    io::stdin().read_to_string(&mut fixture).unwrap();
    let (nodes, edges) = fixture.split_once("--\n").unwrap();
    let mut rows = Vec::new();
    let mut asset_keys = Vec::new();
    for line in nodes.lines() {
        let terms: Vec<_> = line.split_whitespace().collect();
        let kind = match terms[0] {
            "G" => RasterNodeKind::Group,
            "T" => RasterNodeKind::Trace,
            "I" => RasterNodeKind::Image,
            _ => RasterNodeKind::Other,
        };
        let parent = terms[1].parse().ok();
        let subtree_end = terms[2].parse().unwrap();
        rows.push(RasterDependencyNode::new(parent, subtree_end, kind, terms[3] == "1"));
        asset_keys.push(terms[4]);
    }
    for line in edges.lines() {
        let (_, target) = line.split_once(' ').unwrap();
        rows[target.parse::<usize>().unwrap()].require_operand();
    }
    for index in 0..rows.len() {
        let carries = rows[index].parent.is_some_and(|p| rows[p].carries_geometry_to_children());
        rows[index].inherit_operand(carries);
        let packed = rows[index].packed().unwrap();
        println!("{index} {} {} {}", packed >> 1, packed & 1, if rows[index].raster_selected() {asset_keys[index]} else {"-"});
    }
}
