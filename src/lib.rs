// Game State Harbor - A Redis-backed game state synchronization and persistence system

pub mod redis_client;
pub mod state_manager;

use crate::state_manager::StateManager;
use crate::redis_client::RedisClient;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

pub use state_manager::{GameState, GameStateError, ConflictResolutionStrategy};

#[derive(Debug)]
pub struct GameHarbor {
    pub state_manager: Arc<RwLock<StateManager>>,
}

impl GameHarbor {
    pub async fn new(redis_url: &str) -> Result<Self, GameStateError> {
        let redis_client = RedisClient::new(redis_url).await?;
        let state_manager = StateManager::new(redis_client);
        
        Ok(GameHarbor {
            state_manager: Arc::new(RwLock::new(state_manager)),
        })
    }

    pub async fn run_background_tasks(self: Arc<Self>) -> Result<(), GameStateError> {
        self.state_manager.write().await.start_background_tasks().await
    }
}
