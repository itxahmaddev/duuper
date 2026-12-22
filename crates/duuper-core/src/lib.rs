//! Duuper core: everything that does not need a window.

pub mod error;
pub mod model;
pub mod paths;
pub mod process;
pub mod recipes;
pub mod service;
pub mod storage;
pub mod strategy;

pub use error::{AppError, ErrorCode};
pub use service::Duuper;
