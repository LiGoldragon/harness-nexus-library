//! The harness library: what every Harness Nexus, and the Capsule's Launch,
//! share. Its types are declared in `ethos/library.ethos`, vision
//! harness-nexus 1.2.0, and generated whole; how a session's state moves on
//! each event is written here by hand, in `transition`.

mod generated {
    pub mod library;
}
mod transition;

pub use generated::library::*;
