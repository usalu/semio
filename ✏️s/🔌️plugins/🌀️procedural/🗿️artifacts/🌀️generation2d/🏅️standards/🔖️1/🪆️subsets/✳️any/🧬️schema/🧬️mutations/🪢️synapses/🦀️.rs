//! 🪢️ Generation2d synapse mutation leaves: connect, replace and disconnect synapses. Every leaf is generic over the dispatch enum.
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;

#[path = "."]
pub mod connect_synapse {
    #[path = "../🔗️connect-synapse/🦀️.rs"]
    mod component;
    #[path = "../🔗️connect-synapse/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🔗️connect-synapse/↩️inverse/🦀️.rs"]
    pub mod inverse;
    pub use component::*;
}
pub use connect_synapse::connect_synapse;
#[path = "."]
pub mod replace_synapse {
    #[path = "../🔄️replace-synapse/🦀️.rs"]
    mod component;
    #[path = "../🔄️replace-synapse/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🔄️replace-synapse/↩️inverse/🦀️.rs"]
    pub mod inverse;
    pub use component::*;
}
pub use replace_synapse::replace_synapse;
#[path = "."]
pub mod disconnect_synapse {
    #[path = "../✂️disconnect-synapse/🦀️.rs"]
    mod component;
    #[path = "../✂️disconnect-synapse/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../✂️disconnect-synapse/↩️inverse/🦀️.rs"]
    pub mod inverse;
    pub use component::*;
}
pub use disconnect_synapse::disconnect_synapse;
