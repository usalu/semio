# Native Cargo capacity forecast

The Rust capacity-estimates owner now exposes the existing Cargo forecast from checked host policy, estimate history, class lineage and observation time. It returns the reservation ratio, peak ramp duration and whether the exact class has enough of its own absolute peak measurements. It uses the same weighted history as the retained gate. This leaf supplies the inputs to request scaling and ramp-slot selection.

The estimate removes an isolated live high-ratio outlier, decays each sample by the authored half-life and blends each specialization with its pooled prior. Stale low ratios retain only their authored trust. Stale high ratios lose trust with age. An unseen specialization can use a smaller pooled estimate, and pooled estimates cannot raise it above the authored default. Old samples with no peak timestamp use their recorded active duration. The measured flag uses the deepest class’s own weighted absolute peaks, independently of ratio outlier removal and pooled samples.

Rust matched 102 neutral forecasts, including 80 retained estimates, seven outlier cases and 15 additional Cargo cases. The new cases cover exact-class ownership, threshold decay, stale trust, missing near-peak data, and future and fully decayed observations. The retained Bun suite matched the same Python-generated cases and its existing NumPy-checked quantiles, with six tests and 269 assertions. No dependency or manifest changes were needed.

Exact changed paths are in native-cargo-forecast-materials.txt. This qualification covers the portable forecast leaf. The public Cargo request owner separately applies the forecast to actual reservation sizing and release receipts.
