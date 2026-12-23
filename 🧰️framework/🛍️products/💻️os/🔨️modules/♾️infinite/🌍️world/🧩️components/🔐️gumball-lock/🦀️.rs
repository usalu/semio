//! 🔐️ Axis and plane lock, typed values and the live readout of a running gumball drag, the twin of React's
//! `worldGumballLockKeyV1` / `worldGumballConstrainV1` / `worldGumballReadoutV1`; both pass
//! `🌐️World3dHost/🧫️fixtures/🔐️gumball-lock.json`.

use ui_scene::math::Vec3;

const TYPED_CAPACITY: usize = 15;

/// 🧮️ One gumball motion in world space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WorldGumballDragMotion {
    Translate(Vec3),
    Rotate { axis: Vec3, angle: f32 },
    Scale(Vec3),
}

/// 🔒️ The lock and the typed number of one drag.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorldGumballLock {
    pub axis: Option<u8>,
    pub plane: bool,
    typed: [u8; TYPED_CAPACITY],
    typed_len: u8,
}

/// 🧭️ `vector` turned by the unit quaternion `frame`.
pub fn gumball_turned(frame: [f32; 4], vector: Vec3) -> Vec3 {
    let [x, y, z, w] = frame;
    let axis = Vec3::new(x, y, z);
    let cross = axis.cross(vector).scale(2.0);
    vector.add(cross.scale(w)).add(axis.cross(cross))
}

fn parts(vector: Vec3, axes: &[Vec3; 3]) -> [f32; 3] {
    std::array::from_fn(|at| vector.x * axes[at].x + vector.y * axes[at].y + vector.z * axes[at].z)
}

fn axes_of(frame: [f32; 4]) -> [Vec3; 3] {
    [gumball_turned(frame, Vec3::new(1.0, 0.0, 0.0)), gumball_turned(frame, Vec3::new(0.0, 1.0, 0.0)), gumball_turned(frame, Vec3::new(0.0, 0.0, 1.0))]
}

fn largest(values: [f32; 3], from: f32) -> f32 {
    values.into_iter().fold(from, |best, value| if (value - from).abs() > (best - from).abs() { value } else { best })
}

impl WorldGumballLock {
    pub fn typed(&self) -> &str {
        std::str::from_utf8(&self.typed[..usize::from(self.typed_len)]).unwrap_or_default()
    }

    pub fn value(&self) -> Option<f32> {
        self.typed().trim_end_matches('.').parse::<f32>().ok().filter(|value| value.is_finite())
    }

    /// ⌨️ Takes one key; `false` when the key means nothing to a drag.
    pub fn key(&mut self, key: &str, shift: bool) -> bool {
        let len = usize::from(self.typed_len);
        match key {
            "x" | "X" | "y" | "Y" | "z" | "Z" => {
                let axis = match key { "x" | "X" => 0, "y" | "Y" => 1, _ => 2 };
                let off = self.axis == Some(axis) && self.plane == shift;
                self.axis = (!off).then_some(axis);
                self.plane = !off && shift;
            }
            "-" if len > 0 && self.typed[0] == b'-' => {
                self.typed.copy_within(1..len, 0);
                self.typed_len -= 1;
            }
            "-" if len < TYPED_CAPACITY => {
                self.typed.copy_within(0..len, 1);
                self.typed[0] = b'-';
                self.typed_len += 1;
            }
            "." | "," if len < TYPED_CAPACITY && !self.typed().contains('.') => {
                self.typed[len] = b'.';
                self.typed_len += 1;
            }
            "Backspace" => self.typed_len = self.typed_len.saturating_sub(1),
            "-" | "." | "," => {}
            _ => match key.as_bytes() {
                [digit] if digit.is_ascii_digit() => {
                    if len < TYPED_CAPACITY {
                        self.typed[len] = *digit;
                        self.typed_len += 1;
                    }
                }
                _ => return false,
            },
        }
        true
    }

    fn free(&self, at: usize) -> bool {
        self.axis.is_none_or(|axis| if self.plane { at != usize::from(axis) } else { at == usize::from(axis) })
    }

    /// 🔒️ The motion the lock and the typed value leave of `motion`, about the axes of `frame`.
    pub fn constrain(&self, motion: WorldGumballDragMotion, frame: [f32; 4]) -> WorldGumballDragMotion {
        let value = self.value();
        if self.axis.is_none() && value.is_none() {
            return motion;
        }
        let axes = axes_of(frame);
        let single = self.axis.filter(|_| !self.plane).map(usize::from);
        match motion {
            WorldGumballDragMotion::Translate(vector) => {
                let all = parts(vector, &axes);
                let dominant = largest(all, 0.0);
                let mut kept: [f32; 3] = std::array::from_fn(|at| if self.free(at) { all[at] } else { 0.0 });
                if let Some(at) = single.filter(|at| kept[*at].abs() <= 1e-6) {
                    kept[at] = dominant;
                }
                if let Some(value) = value {
                    match single {
                        Some(at) => kept[at] = value,
                        None => {
                            let length = kept.iter().map(|part| part * part).sum::<f32>().sqrt();
                            let first = (0..3).find(|at| self.free(*at)).unwrap_or(0);
                            kept = std::array::from_fn(|at| if length > 1e-9 { kept[at] / length * value } else if at == first { value } else { 0.0 });
                        }
                    }
                }
                WorldGumballDragMotion::Translate(axes[0].scale(kept[0]).add(axes[1].scale(kept[1])).add(axes[2].scale(kept[2])))
            }
            WorldGumballDragMotion::Rotate { axis, angle } => {
                let locked = self.axis.map(|at| axes[usize::from(at)]);
                let turned = locked.unwrap_or(axis);
                let sign = if locked.is_some() && axis.x * turned.x + axis.y * turned.y + axis.z * turned.z < 0.0 { -1.0 } else { 1.0 };
                WorldGumballDragMotion::Rotate { axis: turned, angle: value.map_or(angle * sign, f32::to_radians) }
            }
            WorldGumballDragMotion::Scale(factors) => {
                let all = [factors.x, factors.y, factors.z];
                let amount = value.unwrap_or_else(|| largest(all, 1.0));
                let still = all == [1.0; 3];
                let next: [f32; 3] = std::array::from_fn(|at| {
                    let taken = if self.axis.is_some() { self.free(at) } else { still || all[at] != 1.0 };
                    if taken { amount } else { 1.0 }
                });
                WorldGumballDragMotion::Scale(Vec3::new(next[0], next[1], next[2]))
            }
        }
    }

    /// 💬️ The line a drag shows and announces, from the already constrained motion.
    pub fn readout(&self, motion: WorldGumballDragMotion, frame: [f32; 4], german: bool) -> String {
        let show = |value: f32| {
            let value = if value.abs() < 5e-4 { 0.0 } else { value };
            let text = format!("{value:.3}");
            let text = text.trim_end_matches('0').trim_end_matches('.');
            if german { text.replace('.', ",") } else { text.to_string() }
        };
        let names = ["X", "Y", "Z"];
        let verb = match motion {
            WorldGumballDragMotion::Translate(_) => if german { "Verschieben" } else { "Move" },
            WorldGumballDragMotion::Rotate { .. } => if german { "Drehen" } else { "Rotate" },
            WorldGumballDragMotion::Scale(_) => if german { "Skalieren" } else { "Scale" },
        };
        let place = match (self.axis.map(usize::from), motion) {
            (None, _) => String::new(),
            (Some(axis), WorldGumballDragMotion::Rotate { .. }) => format!(" {} {}", if german { "um" } else { "about" }, names[axis]),
            (Some(axis), _) if self.plane => {
                let plane: String = (0..3).filter(|at| *at != axis).map(|at| names[at]).collect();
                format!(" {} {plane}", if german { "in Ebene" } else { "in plane" })
            }
            (Some(axis), _) => format!(" {} {}", if german { "entlang" } else { "along" }, names[axis]),
        };
        let amounts = match motion {
            WorldGumballDragMotion::Rotate { angle, .. } => format!("{}°", show(angle.to_degrees())),
            WorldGumballDragMotion::Translate(vector) => self.listed(parts(vector, &axes_of(frame)), &show),
            WorldGumballDragMotion::Scale(factors) => self.listed([factors.x, factors.y, factors.z], &show),
        };
        let colon = if self.axis.is_some() || !matches!(motion, WorldGumballDragMotion::Translate(_)) { ":" } else { "" };
        let pending = if self.typed_len > 0 && self.value().is_none() { format!(" [{}]", self.typed()) } else { String::new() };
        format!("{verb}{place}{colon} {amounts}{pending}")
    }

    fn listed(&self, values: [f32; 3], show: &dyn Fn(f32) -> String) -> String {
        (0..3).filter(|at| self.free(*at)).map(|at| show(values[at])).collect::<Vec<_>>().join("; ")
    }
}
