//! 📈️ One-sixth-octave frequency-response estimates from stereo impulse samples.

use std::f64::consts::PI;

/// 📊️ One sixth-octave band's mean positive-bin power in decibels.
#[derive(Clone, Debug, PartialEq)]
pub struct FrequencyBand {
    pub frequency_hz: f64,
    pub left_db: Option<f64>,
    pub right_db: Option<f64>,
}

/// 📈️ Stereo response relative to an impulse of unit amplitude.
#[derive(Clone, Debug, PartialEq)]
pub struct FrequencyResponse {
    pub sample_rate: f64,
    pub resolution_hz: f64,
    pub bands: Vec<FrequencyBand>,
}

const MAX_SAMPLES: usize = 524_288;

#[derive(Clone, Copy, Default)]
struct Complex { real: f64, imaginary: f64 }

fn spectrum(samples: &[f64], size: usize) -> (Vec<Complex>, f64) {
    let peak = samples.iter().fold(0.0_f64, |peak, sample| peak.max(sample.abs()));
    let mut values = vec![Complex::default(); size];
    if peak == 0.0 { return (values, peak); }
    for (value, sample) in values.iter_mut().zip(samples) { value.real = *sample / peak; }
    let mut reversed = 0;
    for index in 1..size {
        let mut bit = size >> 1;
        while reversed & bit != 0 { reversed ^= bit; bit >>= 1; }
        reversed ^= bit;
        if index < reversed { values.swap(index, reversed); }
    }
    let mut width = 2;
    while width <= size {
        let (step_imaginary, step_real) = (-2.0 * PI / width as f64).sin_cos();
        for start in (0..size).step_by(width) {
            let (mut real, mut imaginary) = (1.0, 0.0);
            for offset in 0..width / 2 {
                let left = values[start + offset];
                let right = values[start + offset + width / 2];
                let rotated = Complex {
                    real: right.real * real - right.imaginary * imaginary,
                    imaginary: right.real * imaginary + right.imaginary * real,
                };
                values[start + offset] = Complex { real: left.real + rotated.real, imaginary: left.imaginary + rotated.imaginary };
                values[start + offset + width / 2] = Complex { real: left.real - rotated.real, imaginary: left.imaginary - rotated.imaginary };
                let next_real = real * step_real - imaginary * step_imaginary;
                imaginary = real * step_imaginary + imaginary * step_real;
                real = next_real;
            }
        }
        width *= 2;
    }
    (values, peak)
}

fn first_bin_at_or_above(frequency: f64, resolution: f64, end: usize) -> usize {
    let (mut low, mut high) = (1, end);
    while low < high {
        let middle = low + (high - low) / 2;
        if middle as f64 * resolution < frequency { low = middle + 1; } else { high = middle; }
    }
    low
}

fn band_db(values: &[Complex], peak: f64, start: usize, end: usize) -> Option<f64> {
    if peak == 0.0 || start == end { return None; }
    let scale = values[start..end].iter().map(|value| value.real.hypot(value.imaginary)).fold(0.0_f64, f64::max);
    if scale == 0.0 { return None; }
    let sum = values[start..end].iter().map(|value| {
        let magnitude = value.real.hypot(value.imaginary) / scale;
        magnitude * magnitude
    }).sum::<f64>();
    Some(10.0 * (sum.log10() - ((end - start) as f64).log10()) + 20.0 * scale.log10() + 20.0 * peak.log10())
}

/// 🎛️ Analyzes equal stereo channels at 8–192 kHz using an unnormalized, zero-padded FFT.
/// Empty or zero-power bands are absent values; DC is excluded and Nyquist is included.
pub fn analyze(left: &[f64], right: &[f64], sample_rate: f64) -> Result<FrequencyResponse, &'static str> {
    if !(8000.0..=192000.0).contains(&sample_rate) { return Err("sample rate must be finite and between 8000 and 192000 Hz"); }
    if !(2..=MAX_SAMPLES).contains(&left.len()) || left.len() != right.len() { return Err("stereo channels must have the same length between 2 and 524288"); }
    if left.iter().chain(right).any(|value| !value.is_finite()) { return Err("impulse samples must be finite"); }
    let size = left.len().next_power_of_two();
    let resolution = sample_rate / size as f64;
    let nyquist = sample_rate / 2.0;
    let half_band = 2.0_f64.powf(1.0 / 12.0);
    let (left_spectrum, left_peak) = spectrum(left, size);
    let (right_spectrum, right_peak) = spectrum(right, size);
    let mut bands = Vec::with_capacity(55);
    for exponent in -30..=24 {
        let frequency = 1000.0 * 2.0_f64.powf(exponent as f64 / 6.0);
        let lower = frequency / half_band;
        if lower > nyquist { continue; }
        let upper = frequency * half_band;
        let end = size / 2 + 1;
        let start = first_bin_at_or_above(lower, resolution, end);
        let stop = first_bin_at_or_above(upper, resolution, end);
        bands.push(FrequencyBand {
            frequency_hz: frequency,
            left_db: band_db(&left_spectrum, left_peak, start, stop),
            right_db: band_db(&right_spectrum, right_peak, start, stop),
        });
    }
    Ok(FrequencyResponse { sample_rate, resolution_hz: resolution, bands })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    fn close(actual:f64, expected:f64, tolerance:f64) {
        assert!((actual-expected).abs() <= tolerance, "{actual} != {expected}");
    }

    #[test]
    fn unit_impulses_are_flat_at_zero_db_and_silence_is_null() {
        let response=analyze(&[1.0,0.0], &[0.5,0.0], 8000.0).unwrap();
        assert_eq!(response.sample_rate,8000.0);
        assert_eq!(response.resolution_hz,4000.0);
        assert!(response.bands.iter().all(|band| band.frequency_hz/2_f64.powf(1.0/12.0)<=4000.0));
        let present:Vec<_>=response.bands.iter().filter(|band| band.left_db.is_some()).collect();
        assert_eq!(present.len(),1);
        close(present[0].left_db.unwrap(),0.0,1e-12);
        close(present[0].right_db.unwrap(),20.0*0.5_f64.log10(),1e-12);
        assert!(response.bands.iter().any(|band| band.left_db.is_none()));
        let silent=analyze(&[0.0,0.0], &[0.0,0.0], 48000.0).unwrap();
        assert!(silent.bands.iter().all(|band| band.left_db.is_none() && band.right_db.is_none()));
    }

    #[test]
    fn bins_match_an_independent_direct_dft_with_zero_padding() {
        let left=[0.7,-0.2,0.4,0.1,-0.6,0.25,0.05];
        let right=[-0.1,0.3,0.0,0.2,0.6,-0.4,0.5];
        let sample_rate=8000.0;
        let response=analyze(&left,&right,sample_rate).unwrap();
        let size=8;
        let resolution=sample_rate/size as f64;
        for band in &response.bands {
            let low=band.frequency_hz/2_f64.powf(1.0/12.0);
            let high=band.frequency_hz*2_f64.powf(1.0/12.0);
            let expected=|samples:&[f64]| {
                let powers:Vec<f64>=(1..=size/2).filter(|&k| {
                    let hz=k as f64*resolution; hz>=low && hz<high
                }).map(|k| {
                    let (mut real,mut imaginary)=(0.0,0.0);
                    for (n,&sample) in samples.iter().enumerate() {
                        let phase=-2.0*PI*(k*n) as f64/size as f64;
                        real+=sample*phase.cos(); imaginary+=sample*phase.sin();
                    }
                    real*real+imaginary*imaginary
                }).collect();
                if powers.is_empty() { None } else {
                    let power=powers.iter().sum::<f64>()/powers.len() as f64;
                    (power>0.0).then(||10.0*power.log10())
                }
            };
            for (actual,reference) in [(band.left_db,expected(&left)),(band.right_db,expected(&right))] {
                match (actual,reference) {
                    (Some(a),Some(b)) => close(a,b,1e-10),
                    (None,None) => {},
                    other => panic!("band mismatch {other:?}"),
                }
            }
        }
        close(response.resolution_hz,1000.0,0.0);
    }

    #[test]
    fn faint_bins_do_not_underflow_when_power_is_squared() {
        let response = analyze(&[1.0, 1e-200, 1.0, -1e-200], &[1.0, 1e-200, 1.0, -1e-200], 8000.0).unwrap();
        let band = response.bands.iter().find(|band| band.frequency_hz / 2_f64.powf(1.0 / 12.0) <= 2000.0 && 2000.0 < band.frequency_hz * 2_f64.powf(1.0 / 12.0)).unwrap();
        close(band.left_db.unwrap(), 20.0 * 2e-200_f64.log10(), 1e-9);
    }

    #[test]
    fn extreme_finite_samples_and_invalid_inputs_are_handled() {
        for scale in [f64::MAX, f64::MIN_POSITIVE, f64::from_bits(1)] {
            let response=analyze(&[scale,0.0], &[scale,0.0], 8000.0).unwrap();
            let band=response.bands.iter().find(|band| band.left_db.is_some()).unwrap();
            close(band.left_db.unwrap(),20.0*scale.log10(),1e-10);
        }
        assert!(analyze(&[],&[],48000.0).is_err());
        assert!(analyze(&[1.0],&[1.0],48000.0).is_err());
        assert!(analyze(&[1.0,0.0],&[1.0],48000.0).is_err());
        assert!(analyze(&[f64::NAN,0.0],&[0.0,0.0],48000.0).is_err());
        assert!(analyze(&[0.0,0.0],&[f64::INFINITY,0.0],48000.0).is_err());
        for rate in [f64::NAN,f64::INFINITY,7999.0,192001.0] { assert!(analyze(&[0.0,0.0],&[0.0,0.0],rate).is_err()); }
        let oversized=vec![0.0;524289];
        assert!(analyze(&oversized,&oversized,48000.0).is_err());
    }
}
