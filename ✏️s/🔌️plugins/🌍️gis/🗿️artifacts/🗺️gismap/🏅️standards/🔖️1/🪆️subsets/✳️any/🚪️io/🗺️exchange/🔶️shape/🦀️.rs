//! 🔶️ The geometry every file reader and writer of the map exchange hands over: positions are `[x, y]` or `[x, y, z]`,
//! polygons are an exterior ring followed by its holes.

pub type Position = Vec<f64>;

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Point(Position),
    MultiPoint(Vec<Position>),
    Line(Vec<Position>),
    MultiLine(Vec<Vec<Position>>),
    Polygon(Vec<Vec<Position>>),
    MultiPolygon(Vec<Vec<Vec<Position>>>),
    Collection(Vec<Shape>),
}

impl Shape {
    /// 📍️ Applies `change` to every position.
    pub fn for_positions(&mut self, change: &mut impl FnMut(&mut Position)) {
        match self {
            Self::Point(position) => change(position),
            Self::MultiPoint(path) | Self::Line(path) => path.iter_mut().for_each(change),
            Self::MultiLine(paths) | Self::Polygon(paths) => paths.iter_mut().flatten().for_each(change),
            Self::MultiPolygon(polygons) => polygons.iter_mut().flatten().flatten().for_each(change),
            Self::Collection(members) => members.iter_mut().for_each(|member| member.for_positions(change)),
        }
    }
}
