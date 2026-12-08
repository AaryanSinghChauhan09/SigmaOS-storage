#![forbid(unsafe_code)]
//! SigmaOS-storage — storage model.
//!
//! Models block devices, volume management, partition tables,
//! snapshot management, and basic I/O scheduling. Deterministic
//! and std-only (no actual hardware access).

pub mod block;
pub mod io;
pub mod partition;
pub mod sigmadiskmanager;
/// Storage volume management module.
pub mod sigmastorage;
pub mod snapshot;
pub mod volume;

pub use block::{BlockDevice, BlockOp, BlockResult};
pub use io::{IoRequest, IoScheduler};
pub use partition::{GptEntry, Partition, PartitionTable};
pub use snapshot::{Snapshot, SnapshotManager};
pub use volume::{Volume, VolumeManager};

/// RAID array management: levels, devices, activation.
pub mod sigmaraid;
