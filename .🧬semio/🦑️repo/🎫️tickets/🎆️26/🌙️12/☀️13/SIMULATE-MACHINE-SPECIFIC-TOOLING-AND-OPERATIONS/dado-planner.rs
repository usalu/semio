//! 🪚️ Through-feed planning for a table saw carrying one stacked dado cutter.

/// 🧰️ The equipped circular stack and the installed table feed limits.
#[derive(Clone, Copy, Debug)]
pub struct DadoTool {
    pub radius: f64,
    pub width: f64,
    pub exposure: f64,
    pub remaining_web: f64,
    pub travel: f64,
}

/// 📐️ A pass in the stock frame with the blade axle along Y.
#[derive(Clone, Copy, Debug)]
pub struct DadoPass {
    pub feed: [f64; 2],
    pub fence: f64,
}

/// 📏️ The shaft line at both passes through the meshing limits and the exact continued groove.
#[derive(Clone, Copy, Debug)]
pub struct DadoPlan {
    stock: [[f64;3];2],
    pub blade_centers: [[f64; 3]; 2],
    pub groove: [[f64; 3]; 2],
    pub approach: f64,
    pub removed_volume: f64,
}

impl DadoPlan {
    /// 📦️ Returns the certified blank that the chosen feed crosses.
    pub fn stock_bounds(&self) -> [[f64;3];2] { self.stock }
}

/// 🪵️ Admits a straight feed that fully clears both timber ends and leaves the requested web.
pub fn plan_dado(
    [min, max]: [[f64; 3]; 2], timber: bool, tool: DadoTool, pass: DadoPass, tolerance: f64,
) -> Option<DadoPlan> {
    let DadoTool { radius, width, exposure, remaining_web, travel } = tool;
    let DadoPass { feed: [start, end], fence } = pass;
    if !timber || !tolerance.is_finite() || tolerance <= 0.0
        || ![radius,width,exposure,remaining_web,travel].into_iter().all(|length| length.is_finite() && length > tolerance)
        || !min.into_iter().chain(max).chain([start,end,fence]).all(f64::is_finite)
        || (0..3).any(|axis| max[axis]-min[axis] <= tolerance)
        || exposure >= radius || max[2] - min[2] < exposure + remaining_web.max(exposure) {
        return None;
    }
    let half_width = width * 0.5;
    let approach = (exposure * (2.0 * radius - exposure)).sqrt();
    let spindle_z = min[2] + exposure - radius;
    let groove = [[min[0], fence-half_width, min[2]], [max[0], fence+half_width, min[2]+exposure]];
    let removed_volume = (max[0]-min[0])*width*exposure;
    if ![approach, spindle_z, removed_volume].into_iter().all(f64::is_finite)
        || groove[0][1] <= min[1]+tolerance || groove[1][1] >= max[1]-tolerance
        || start > min[0]-approach || end < max[0]+approach || end-start > travel {
        return None;
    }
    Some(DadoPlan { stock:[min,max], blade_centers: [[start,fence,spindle_z],[end,fence,spindle_z]], groove, approach, removed_volume })
}
