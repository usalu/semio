//! 🧊️ The model card: a linked mesh as a shaded picture, a hidden-line drawing or both, seen by an orbit camera.
//!
//! @see 📥️ `📥️decode/🦀️.rs`, 📐️ `📐️view/🦀️.rs`, ✂️ `✂️lines/🦀️.rs`, 🌗️ `🌗️raster/🦀️.rs`

#[path = "📥️decode/🦀️.rs"]
mod decode;
#[path = "✂️lines/🦀️.rs"]
mod lines;
#[path = "🌗️raster/🦀️.rs"]
mod raster;
#[path = "📐️view/🦀️.rs"]
mod view;

use decode::{Decoder, Fault, Soup};
use lines::{Edges, Occluders};
use raster::{brightness, Clusters, Raster};
use semio_s_artifact_layout_card::*;
use view::{Projected, View};

const UNIT: usize = 64;
const PREVIEW_PIXELS: usize = 1 << 19;
const EXACT_PIXELS: usize = 1 << 21;
const PARTIALS: usize = 8;

const fn label(en: &'static str, de: &'static str) -> CardLabel {
    CardLabel { en, de }
}

const fn angle(key: &'static str, name: CardLabel, default: &'static str) -> CardField {
    CardField { key, label: name, kind: CardFieldKind::Number { minimum: -360.0, maximum: 360.0, step: 5.0 }, default }
}

static FIELDS: &[CardField] = &[
    CardField {
        key: "projection",
        label: label("Projection", "Projektion"),
        kind: CardFieldKind::Choice {
            options: &[
                CardChoice { value: "orthographic", label: label("Orthographic", "Parallel") },
                CardChoice { value: "perspective", label: label("Perspective", "Perspektive") },
            ],
        },
        default: "\"orthographic\"",
    },
    angle("yaw", label("Yaw", "Drehung"), "35"),
    angle("pitch", label("Pitch", "Neigung"), "25"),
    angle("roll", label("Roll", "Rollwinkel"), "0"),
    CardField { key: "zoom", label: label("Zoom", "Vergrößerung"), kind: CardFieldKind::Number { minimum: 0.05, maximum: 20.0, step: 0.05 }, default: "1" },
    CardField {
        key: "style",
        label: label("Style", "Darstellung"),
        kind: CardFieldKind::Choice {
            options: &[
                CardChoice { value: "shaded", label: label("Shaded", "Schattiert") },
                CardChoice { value: "lines", label: label("Line drawing", "Strichzeichnung") },
                CardChoice { value: "shaded-lines", label: label("Shaded with lines", "Schattiert mit Linien") },
            ],
        },
        default: "\"shaded-lines\"",
    },
    CardField { key: "color", label: label("Model color", "Modellfarbe"), kind: CardFieldKind::Color, default: "\"#cbd5e1ff\"" },
    CardField { key: "lineColor", label: label("Line color", "Linienfarbe"), kind: CardFieldKind::Color, default: "\"#0f172aff\"" },
    CardField { key: "lineWidth", label: label("Line width", "Linienbreite"), kind: CardFieldKind::Number { minimum: 0.0, maximum: 100.0, step: 0.25 }, default: "1" },
    CardField { key: "creaseAngle", label: label("Crease angle", "Kantenwinkel"), kind: CardFieldKind::Number { minimum: 0.0, maximum: 180.0, step: 1.0 }, default: "30" },
    CardField { key: "background", label: label("Background", "Hintergrund"), kind: CardFieldKind::Color, default: "\"#ffffff00\"" },
];

/// 📇️ What the host shows for model cards.
pub static DESCRIPTOR: CardDescriptor = CardDescriptor {
    kind: "model",
    label: label("3D model", "3D-Modell"),
    description: label("A linked mesh, shaded or as a line drawing", "Ein verknüpftes Netz, schattiert oder als Strichzeichnung"),
    icon: "box",
    default_size: [240.0, 180.0],
    fields: FIELDS,
    media: &[
        CardMedia { mime: "model/gltf-binary", extensions: &["glb"] },
        CardMedia { mime: "model/gltf+json", extensions: &["gltf"] },
        CardMedia { mime: "model/obj", extensions: &["obj"] },
        CardMedia { mime: "model/stl", extensions: &["stl"] },
        CardMedia { mime: "model/ply", extensions: &["ply"] },
    ],
};

/// 🧩️ The registry row.
pub const ENTRY: CardEntry = CardEntry { descriptor: &DESCRIPTOR, open: |input| Box::new(ModelJob::new(input)) };

struct Look {
    perspective: bool,
    angles: [f64; 3],
    zoom: f64,
    shaded: bool,
    lined: bool,
    color: CardColor,
    line: CardColor,
    width: f64,
    crease: f64,
    background: CardColor,
}

#[derive(Clone, Copy)]
enum Phase {
    Decode,
    Bounds,
    Project,
    Coarse,
    Normals,
    Shade,
    Edges,
    Grid,
    Hide,
}

struct ModelJob {
    size: [f64; 2],
    fidelity: CardFidelity,
    look: Look,
    decoder: Result<Decoder, Fault>,
    soup: Soup,
    phase: Phase,
    at: usize,
    done: usize,
    bounds: [[f64; 3]; 2],
    radius: f64,
    view: Option<View>,
    camera: Vec<[f64; 3]>,
    projected: Vec<Projected>,
    clusters: Vec<Clusters>,
    groups: Vec<[Option<usize>; 3]>,
    raster: Raster,
    picture: Option<CardImage>,
    edges: Edges,
    occluders: Occluders,
    visible: Vec<[[f64; 2]; 2]>,
    partial: Option<CardDrawing>,
}

impl ModelJob {
    fn new(input: CardInput) -> Self {
        let CardInput { size, content, asset, fidelity } = input;
        let number = |key: &str| content.number(&DESCRIPTOR, key);
        let style = content.text(&DESCRIPTOR, "style");
        let width = number("lineWidth").min(size[0].min(size[1]) * 0.25);
        let look = Look {
            perspective: content.text(&DESCRIPTOR, "projection") == "perspective",
            angles: [number("yaw"), number("pitch"), number("roll")],
            zoom: number("zoom"),
            shaded: style != "lines",
            lined: style != "shaded" && width > 0.0,
            color: content.color(&DESCRIPTOR, "color"),
            line: content.color(&DESCRIPTOR, "lineColor"),
            width,
            crease: number("creaseAngle"),
            background: content.color(&DESCRIPTOR, "background"),
        };
        let decoder = asset.map_or_else(|| Ok(Decoder::cube()), |asset| Decoder::open(&asset.mime, asset.bytes));
        Self {
            size,
            fidelity,
            look,
            decoder,
            soup: Soup::default(),
            phase: Phase::Decode,
            at: 0,
            done: 0,
            bounds: [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]],
            radius: 0.0,
            view: None,
            camera: Vec::new(),
            projected: Vec::new(),
            clusters: Vec::new(),
            groups: Vec::new(),
            raster: Raster::default(),
            picture: None,
            edges: Edges::default(),
            occluders: Occluders::default(),
            visible: Vec::new(),
            partial: None,
        }
    }

    fn corners(&self, triangle: usize) -> [Projected; 3] {
        self.soup.triangles[triangle].map(|corner| self.projected[corner as usize])
    }

    fn face_normal(&self, triangle: usize) -> [f64; 3] {
        let [a, b, c] = self.soup.triangles[triangle].map(|corner| self.camera[corner as usize]);
        let u: [f64; 3] = std::array::from_fn(|axis| b[axis] - a[axis]);
        let v: [f64; 3] = std::array::from_fn(|axis| c[axis] - a[axis]);
        [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
    }

    fn towards(&self, corner: u32) -> [f64; 3] {
        self.view.expect("framed").towards(self.camera[corner as usize])
    }

    fn picture(&self) -> CardImage {
        CardImage { at: [0.0, 0.0], size: self.size, columns: self.raster.columns, rows: self.raster.rows, pixels: self.raster.pixels(self.look.color), window: [0.0, 0.0, 1.0, 1.0] }
    }

    fn drawing(&self, picture: Option<&CardImage>) -> CardDrawing {
        let mut nodes = Vec::new();
        if self.look.background[3] > 0.0 {
            let segments = drawing::rectangle(0.0, 0.0, self.size[0], self.size[1]);
            nodes.push(CardNode::Path(CardPath { segments, fill: Some(self.look.background), ..CardPath::default() }));
        }
        let mut content: Vec<CardNode> = picture.cloned().map(CardNode::Image).into_iter().collect();
        let mut outside = false;
        if !self.visible.is_empty() {
            let reach = self.look.width * 0.5;
            let mut segments = Vec::new();
            for line in lines::chain(&self.visible) {
                outside |= line.iter().any(|point| (0..2).any(|axis| point[axis] < reach - 1e-9 || point[axis] > self.size[axis] - reach + 1e-9));
                segments.push(CardSegment::Move { to: line[0] });
                segments.extend(line[1..].iter().map(|point| CardSegment::Line { to: *point }));
            }
            let stroke = CardStroke { cap: CardCap::Round, join: CardJoin::Round, ..CardStroke::solid(self.look.line, self.look.width) };
            content.push(CardNode::Path(CardPath { segments, stroke: Some(stroke), ..CardPath::default() }));
        }
        if outside {
            let clip = CardClip { segments: drawing::rectangle(0.0, 0.0, self.size[0], self.size[1]), rule: CardRule::NonZero };
            nodes.push(CardNode::Group { transform: IDENTITY, clip: Some(clip), alpha: 1.0, children: content });
        } else {
            nodes.extend(content);
        }
        CardDrawing { size: self.size, nodes }
    }

    fn enter(&mut self, phase: Phase) {
        (self.phase, self.at) = (phase, 0);
    }

    fn item(&mut self, left: &mut usize) -> Result<bool, Fault> {
        let (triangles, vertices) = (self.soup.triangles.len(), self.soup.positions.len());
        let mut cost = 1;
        match self.phase {
            Phase::Decode => {
                let decoder = self.decoder.as_mut().map_err(|fault| fault.clone())?;
                let before = *left;
                let complete = decoder.step(&mut self.soup, left)?;
                self.done += before - *left;
                if complete {
                    self.enter(Phase::Bounds);
                }
                return Ok(false);
            }
            Phase::Bounds => {
                if self.at < vertices {
                    let position = self.soup.positions[self.at];
                    for axis in 0..3 {
                        self.bounds[0][axis] = self.bounds[0][axis].min(position[axis]);
                        self.bounds[1][axis] = self.bounds[1][axis].max(position[axis]);
                    }
                    self.at += 1;
                } else {
                    let centre: [f64; 3] = std::array::from_fn(|axis| (self.bounds[0][axis] + self.bounds[1][axis]) * 0.5);
                    self.radius = self.soup.positions.iter().map(|p| (0..3).map(|axis| (p[axis] - centre[axis]).powi(2)).sum::<f64>()).fold(0.0, f64::max).sqrt();
                    let fit = (self.size[0].min(self.size[1]) - if self.look.lined { self.look.width } else { 0.0 }) * self.look.zoom;
                    self.view = Some(View::new(self.look.angles, self.look.perspective, centre, self.radius, self.size, fit));
                    self.enter(Phase::Project);
                }
            }
            Phase::Project => {
                let view = self.view.expect("framed");
                if self.at < vertices {
                    let camera = view.camera(self.soup.positions[self.at]);
                    self.camera.push(camera);
                    self.projected.push(view.project(camera));
                    self.at += 1;
                } else if self.look.shaded {
                    self.raster = Raster::new(self.size, self.fidelity.pixels_per_unit() * 0.25, PREVIEW_PIXELS / 16, 1);
                    self.enter(Phase::Coarse);
                } else {
                    self.enter(Phase::Edges);
                }
            }
            Phase::Coarse => {
                if self.at < triangles {
                    let corner = self.soup.triangles[self.at][0];
                    let light = brightness(self.face_normal(self.at), self.towards(corner));
                    cost += self.raster.triangle(self.corners(self.at), [light; 3]) / UNIT;
                    self.at += 1;
                } else {
                    let picture = self.picture();
                    self.partial = Some(self.drawing(Some(&picture)));
                    self.clusters = vec![Clusters::default(); vertices];
                    self.enter(Phase::Normals);
                }
            }
            Phase::Normals => {
                if self.at < triangles {
                    let normal = self.face_normal(self.at);
                    let cosine = self.look.crease.min(89.0).to_radians().cos() - 1e-9;
                    let corners = self.soup.triangles[self.at];
                    self.groups.push(corners.map(|corner| self.clusters[corner as usize].add(normal, cosine)));
                    self.at += 1;
                } else {
                    let (limit, density) = match self.fidelity {
                        CardFidelity::Preview { pixels_per_unit } => (PREVIEW_PIXELS, pixels_per_unit),
                        CardFidelity::Exact { pixels_per_unit } => (EXACT_PIXELS, pixels_per_unit),
                    };
                    self.raster = Raster::new(self.size, density, limit, 2);
                    self.enter(Phase::Shade);
                }
            }
            Phase::Shade => {
                if self.at < triangles {
                    let flat = self.face_normal(self.at);
                    let corners = self.soup.triangles[self.at];
                    let light = std::array::from_fn(|index| {
                        let normal = self.groups[self.at][index].map_or(flat, |group| self.clusters[corners[index] as usize].normal(group));
                        brightness(normal, self.towards(corners[index]))
                    });
                    cost += self.raster.triangle(self.corners(self.at), light) / UNIT;
                    self.at += 1;
                } else {
                    self.picture = Some(self.picture());
                    self.raster = Raster::default();
                    if self.look.lined {
                        self.partial = Some(self.drawing(self.picture.as_ref()));
                        self.enter(Phase::Edges);
                    } else {
                        return Ok(true);
                    }
                }
            }
            Phase::Edges => {
                if !self.look.lined {
                    return Ok(true);
                }
                if self.at < triangles {
                    self.edges.add(self.soup.triangles[self.at]);
                    self.at += 1;
                } else {
                    let bounds = self.projected.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |b, p| {
                        [b[0].min(p.at[0]), b[1].min(p.at[1]), b[2].max(p.at[0]), b[3].max(p.at[1])]
                    });
                    self.occluders = Occluders::new(bounds, triangles);
                    self.enter(Phase::Grid);
                }
            }
            Phase::Grid => {
                if self.at < triangles {
                    cost += self.occluders.add(self.at as u32, self.corners(self.at)) / 8;
                    self.at += 1;
                } else {
                    self.enter(Phase::Hide);
                }
            }
            Phase::Hide => {
                let Some(edge) = self.edges.list.get(self.at).copied() else { return Ok(true) };
                self.at += 1;
                let [from, to] = edge.ends.map(|end| self.projected[end as usize]);
                let positions = &self.soup.positions;
                let drawn = edge.faces != 2
                    || lines::fold(positions[edge.ends[0] as usize], positions[edge.ends[1] as usize], positions[edge.opposite[0] as usize], positions[edge.opposite[1] as usize]) > self.look.crease + 1e-6
                    || lines::silhouette([from.at, to.at], self.projected[edge.opposite[0] as usize].at, self.projected[edge.opposite[1] as usize].at);
                if drawn {
                    let tolerance = self.view.expect("framed").tolerance(self.radius);
                    let (triangles, projected) = (&self.soup.triangles, &self.projected);
                    let (intervals, tried) = self.occluders.visible(from, to, tolerance, |index| triangles[index as usize].map(|corner| projected[corner as usize]));
                    cost += tried / 8;
                    for interval in intervals {
                        self.visible.push(interval.map(|t| std::array::from_fn(|axis| from.at[axis] + (to.at[axis] - from.at[axis]) * t)));
                    }
                }
                if self.at % (self.edges.list.len() / PARTIALS).max(256) == 0 {
                    self.partial = Some(self.drawing(self.picture.as_ref()));
                }
            }
        }
        self.done += cost;
        *left = left.saturating_sub(cost);
        Ok(false)
    }

    fn progress(&self) -> CardProgress {
        let decoding = self.decoder.as_ref().map_or(1, Decoder::size);
        let drawing = self.soup.triangles.len().max(decoding) * 6;
        CardProgress { done: self.done, total: (decoding + drawing).max(self.done + 1) }
    }
}

fn held<T>(list: &Vec<T>) -> usize {
    list.capacity() * size_of::<T>()
}

impl CardJob for ModelJob {
    fn bytes(&self) -> usize {
        held(&self.soup.positions) + held(&self.soup.triangles) + held(&self.camera) + held(&self.projected) + held(&self.clusters) + held(&self.groups) + held(&self.visible) + held(&self.edges.list) + self.raster.bytes()
    }

    fn step(&mut self, budget: CardBudget, _: &dyn CardServices) -> CardTurn {
        let mut left = budget.units.max(1).saturating_mul(UNIT);
        while left > 0 {
            match self.item(&mut left) {
                Ok(false) => {}
                Ok(true) => return CardTurn::Ready { drawing: self.drawing(self.picture.as_ref()), issues: Vec::new() },
                Err(fault) => return CardTurn::Refused { issue: issue(fault) },
            }
        }
        CardTurn::Pending { progress: self.progress(), partial: self.partial.take() }
    }
}

fn issue(fault: Fault) -> CardIssue {
    let (code, en, de) = match fault {
        Fault::Broken([en, de]) => ("card-model-broken", format!("The model file is damaged: {en}."), format!("Die Modelldatei ist beschädigt: {de}.")),
        Fault::Unsupported([en, de]) => ("card-model-unsupported", format!("The model file cannot be read: {en}."), format!("Die Modelldatei kann nicht gelesen werden: {de}.")),
        Fault::Empty => ("card-model-empty", "The model file holds no surfaces.".to_owned(), "Die Modelldatei enthält keine Flächen.".to_owned()),
        Fault::TooLarge => (
            "card-model-too-large",
            format!("The model has more than {} triangles; simplify it.", decode::MAXIMUM_TRIANGLES),
            format!("Das Modell hat mehr als {} Dreiecke; bitte vereinfachen.", decode::MAXIMUM_TRIANGLES),
        ),
    };
    CardIssue { code, severity: CardSeverity::Error, en, de }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
