//! Game State Harbor - A Redis-backed game state synchronization and persistence system
//!
//! This crate provides real-time game state management with automatic failover
//! and cross-server synchronization for distributed multiplayer games.

pub mod error;
pub mod redis_client;
pub mod state_manager;
pub mod sync_service;

pub use error::GameStateError;
pub use state_manager::{GameState, StateManager};
pub use sync_service::SyncService;

#[cfg(test)]
mod tests {
    #[test]
    fn it_works() {
        assert_eq!(2 + 2, 4);
    }
}