#![allow(dead_code)]
enum Facing { Front, Back, EdgeOn }
enum SolidFamily { Wall, CurtainWall, Window, Door, Column, Beam, Slab, Roof, Stair, Ramp, Railing, Ceiling, WallSweep, Component, Mep }
struct Tri { world: [[f64;3];3], drawn: [[f64;3];3], normal: [f64;3], facing: Facing }
struct Body { element: String, family: SolidFamily, tris: Vec<Tri> }
struct Region { outer: Vec<[f64;2]>, holes: Vec<Vec<[f64;2]>> }
enum BooleanFillRule { Nonzero, Evenodd }
struct BooleanOperand { contours: Vec<Vec<[f64;2]>>, fill_rule: BooleanFillRule }
#[no_mangle] fn shape(body: Body, region: Region, operand: BooleanOperand) { std::hint::black_box((body,region,operand)); }
