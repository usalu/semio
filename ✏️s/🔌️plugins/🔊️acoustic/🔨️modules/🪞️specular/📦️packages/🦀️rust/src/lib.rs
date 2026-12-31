//! 🪞️ Retained specular analysis and native result encoding.

pub mod result;
pub mod frequency_result;
mod source;
mod custody;
mod frequency_custody;
mod frequency_job;
mod job;

pub use custody::SpecularSeed;
pub use frequency_custody::FrequencySeed;
pub use job::SpecularJob;
pub use frequency_job::FrequencyJob;
