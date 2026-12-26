//! Clean-room Rust port of ngPost v4.16 (CLI behaviour).
//!
//! Every wire-format detail here was derived from black-box observation of
//! ngPost.exe (captured articles, NZB files and NNTP sessions), not from its source.

pub mod check;
pub mod cli;
pub mod conf;
pub mod lang;
pub mod nntp;
pub mod nzb;
pub mod post;
pub mod poster;
pub mod tools;
pub mod upload;
pub mod util;
pub mod yenc;