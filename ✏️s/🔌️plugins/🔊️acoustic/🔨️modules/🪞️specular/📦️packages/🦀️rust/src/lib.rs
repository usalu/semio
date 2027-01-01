//! 🪞️ Retained specular analysis and native result encoding.

pub mod result;
pub mod frequency_result;
pub mod correlation_result;
mod csv_number;
mod source;
mod custody;
mod frequency_custody;
mod frequency_job;
mod job;

pub use custody::SpecularSeed;
pub use frequency_custody::FrequencySeed;
pub use job::SpecularJob;
mod coverage_job;
pub use coverage_job::CoverageJob;
pub use frequency_job::FrequencyJob;
