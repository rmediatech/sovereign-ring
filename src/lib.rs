//! # Sovereign Ring (`sovereign-ring`)
//! OJP Strictly Bounded Ring Buffer & Stream Tail Engine.

pub mod provenance;
pub mod ring;

pub use provenance::{verify_sovereign_watermark, SOVEREIGN_LEDGER_MARK, SOVEREIGN_MASTER_KEY_ID};
pub use ring::RingBuffer;
