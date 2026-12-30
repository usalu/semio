//! 🌡️ Bounded transient homogeneous plate conduction for a partial EN 1993-1-2 §4.3 thermal calculation.

/// 🧱️ Rectangular material and constant inward face fluxes [left, right, bottom, top], in SI units and Kelvin.
#[derive(Clone, Copy, Debug)]
pub struct Plate {
    pub width: f64, pub height: f64, pub density: f64, pub capacity: f64, pub conductivity: f64,
    pub initial: f64, pub duration: f64, pub flux: [f64; 4], pub x: f64, pub y: f64,
}

/// 🚧️ Why there is no temperature: an input that is no plate or a grid that is none, more work than the budget, a temperature at or below absolute zero, or the caller's stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    Input,
    Work,
    Temperature,
    Cancelled,
}

/// 🌡️ Solves a cell-centred finite-volume field and samples it; the callback reports steps and cancels on false.
pub fn solve(plate: &Plate, nx: usize, ny: usize, progress: &mut impl FnMut(usize, usize) -> bool) -> Result<f64, Fault> {
    let Plate { width, height, density, capacity, conductivity, initial, duration, flux, x, y } = *plate;
    if ![width, height, density, capacity, conductivity, initial].into_iter().all(|v| v.is_finite() && v > 0.0)
        || ![duration, x, y].into_iter().all(f64::is_finite) || duration < 0.0 || x < 0.0 || x > width || y < 0.0 || y > height
        || !flux.into_iter().all(f64::is_finite) || nx < 2 || ny < 2 { return Err(Fault::Input); }
    let cells = nx.checked_mul(ny).filter(|n| *n <= 8192).ok_or(Fault::Work)?;
    let (dx, dy) = (width / nx as f64, height / ny as f64);
    let alpha = conductivity / (density * capacity);
    let stable = 0.9 / (2.0 * alpha * (dx.recip().powi(2) + dy.recip().powi(2)));
    if !stable.is_finite() || stable <= 0.0 { return Err(Fault::Work); }
    let count = (duration / stable).ceil();
    if !count.is_finite() || count > 1_000_000.0 || count * cells as f64 > 1_000_000.0 { return Err(Fault::Work); }
    let count = count as usize;
    if !progress(0, count) { return Err(Fault::Cancelled); }
    if count == 0 { return Ok(initial); }
    let dt = duration / count as f64;
    let mut field = vec![initial; cells];
    let mut next = field.clone();
    for step in 0..count {
        if !progress(step + 1, count) { return Err(Fault::Cancelled); }
        for j in 0..ny {
            for i in 0..nx {
                let k = j * nx + i;
                let mut heat = 0.0;
                if i > 0 { heat += conductivity * (field[k - 1] - field[k]) * dy / dx; } else { heat += flux[0] * dy; }
                if i + 1 < nx { heat += conductivity * (field[k + 1] - field[k]) * dy / dx; } else { heat += flux[1] * dy; }
                if j > 0 { heat += conductivity * (field[k - nx] - field[k]) * dx / dy; } else { heat += flux[2] * dx; }
                if j + 1 < ny { heat += conductivity * (field[k + nx] - field[k]) * dx / dy; } else { heat += flux[3] * dx; }
                next[k] = field[k] + heat * dt / (density * capacity * dx * dy);
                if !next[k].is_finite() || next[k] <= 0.0 { return Err(Fault::Temperature); }
            }
        }
        std::mem::swap(&mut field, &mut next);
    }
    let locate = |value: f64, spacing: f64, count: usize| {
        let position = (value / spacing - 0.5).clamp(0.0, (count - 1) as f64);
        let a = position.floor() as usize;
        (a, (a + 1).min(count - 1), position - a as f64)
    };
    let (i0, i1, tx) = locate(x, dx, nx);
    let (j0, j1, ty) = locate(y, dy, ny);
    let lo = field[j0 * nx + i0] * (1.0 - tx) + field[j0 * nx + i1] * tx;
    let hi = field[j1 * nx + i0] * (1.0 - tx) + field[j1 * nx + i1] * tx;
    let boundary = flux[0] * (dx / 2.0 - x).max(0.0) + flux[1] * (x - (width - dx / 2.0)).max(0.0)
        + flux[2] * (dy / 2.0 - y).max(0.0) + flux[3] * (y - (height - dy / 2.0)).max(0.0);
    Ok(lo * (1.0 - ty) + hi * ty + boundary / conductivity)
}
