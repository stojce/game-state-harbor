use std::collections::HashMap;
use tokio::sync::RwLock;
use tracing::{error, info, warn};
use serde::{Serialize, Deserialize};

use crate::redis_client::RedisClient;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameState {
    pub id: String,
    pub data: HashMap<String, String>,
    pub version: u64,
}

#[derive(Debug)]
pub enum StateError {
    RedisError(String),
    SerializationError(String),
    NotFound(String),
}

impl std::fmt::Display for StateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StateError::RedisError(msg) => write!(f, "Redis error: {}", msg),
            StateError::SerializationError(msg) => write!(f, "Serialization error: {}", msg),
            StateError::NotFound(id) => write!(f, "State not found: {}", id),
        }
    }
}

impl std::error::Error for StateError {}

pub struct StateManager {
    redis_client: RedisClient,
    states: RwLock<HashMap<String, GameState>>,
}

impl StateManager {
    pub fn new(redis_client: RedisClient) -> Self {
        Self {
            redis_client,
            states: RwLock::new(HashMap::new()),
        }
    }

    pub async fn get_state(&self, id: &str) -> Result<GameState, StateError> {
        // First check if we have the state in memory
        let states = self.states.read().await;
        if let Some(state) = states.get(id) {
            info!("Retrieved state {} from memory cache", id);
            return Ok(state.clone());
        }
        drop(states); // Release the read lock before acquiring write lock

        // If not in memory, try to load from Redis
        match self.redis_client.get_state(id).await {
            Ok(Some(game_state)) => {
                info!("Loaded state {} from Redis", id);
                let mut states = self.states.write().await;
                states.insert(id.to_string(), game_state.clone());
                Ok(game_state)
            }
            Ok(None) => {
                warn!("State {} not found in Redis", id);
                Err(StateError::NotFound(id.to_string()))
            }
            Err(e) => {
                error!("Failed to retrieve state {}: {}", id, e);
                Err(StateError::RedisError(e.to_string()))
            }
        }
    }

    pub async fn save_state(&self, state: GameState) -> Result<(), StateError> {
        match self.redis_client.save_state(&state).await {
            Ok(_) => {
                info!("Saved state {} to Redis", state.id);
                let mut states = self.states.write().await;
                states.insert(state.id.clone(), state);
                Ok(())
            }
            Err(e) => {
                error!("Failed to save state {} to Redis: {}", state.id, e);
                Err(StateError::RedisError(e.to_string()))
            }
        }
    }

    pub async fn update_state(&self, id: &str, updates: HashMap<String, String>) -> Result<GameState, StateError> {
        let mut current_state = match self.get_state(id).await {
            Ok(state) => state,
            Err(StateError::NotFound(_)) => {
                // Create a new state if it doesn't exist
                GameState {
                    id: id.to_string(),
                    data: HashMap::new(),
                    version: 0,
                }
            }
            Err(e) => return Err(e),
        };

        for (key, value) in updates {
            current_state.data.insert(key, value);
        }
        current_state.version += 1;

        self.save_state(current_state.clone()).await?;
        Ok(current_state)
    }
}
