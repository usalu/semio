//! 🧪️ Puzzle 2D mutation and retained clone laws.

#[cfg(test)]
extern crate semio_os_kernel as dsl;
#[cfg(test)]
extern crate semio_os_kernel as protocol;
#[cfg(test)]
use semio_s_artifact_puzzle_2d_mutations::{Puzzle2dSnapshot, standards};

#[cfg(test)]
#[path = "../../🦀️.rs"]
mod mutation_laws;
#[cfg(test)]
#[path = "../../../../../📸️snapshot/🧪️tests/🧬️retained-clone/🧬️mutation.rs"]
mod retained_mutation_clone_laws;
