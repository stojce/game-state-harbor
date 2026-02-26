#![warn(missing_docs)]
//! Game State Harbor - A Redis-backed game state synchronization and persistence system
//! 
//! This crate provides real-time game state synchronization across multiple servers
//! with automatic persistence and failover capabilities.

pub mod state_manager;
pub mod redis_client;

pub use state_manager::{StateManager, GameState, StateError};
pub use redis_client::RedisClient;
