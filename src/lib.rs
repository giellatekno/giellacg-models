//! giellacg-models
//!
//! The model of a giella-cg analysis: [`Cohort`]s with [`Reading`]s, whose
//! [`Analysis`] is a list of [`Tag`]s with a [`Pos`]. Independent of the
//! format the analysis came in: the giella-cg text format and vislcg3's JSON
//! both turn into these types (see the `giellacgparser` crate).
//!
//! All types borrow their strings (`&'a str`) from wherever they were read.
//!
//! The part of this crate that needs thought is how a list of tag strings is
//! interpreted: see [`Analysis::from_tags`].

mod analysis;
mod cohort;
mod pos;
mod reading;
mod tag;

pub use analysis::Analysis;
pub use cohort::Cohort;
pub use pos::{Pos, PosFromStrError, is_pos};
pub use reading::Reading;
pub use tag::Tag;
