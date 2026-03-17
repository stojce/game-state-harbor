use crate::redis_client::RedisClient;
use log::{debug, error, info, warn};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;
use tokio::time::sleep;
use tokio::task;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameState {
    pub id: String,
    pub data: HashMap<String, String>,
    pub version: u64,
    pub timestamp: u64,
}

#[derive(Debug)]
pub enum ConflictResolutionStrategy {
    LastWriteWins,
    FirstWriteWins,
    Custom(fn(&GameState, &GameState) -> GameState),
}

#[derive(Debug)]
pub enum GameStateError {
    RedisError(String),
    SerializationError(String),
    ValidationError(String),
    NetworkError(String),
}

impl std::fmt::Display for GameStateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GameStateError::RedisError(msg) => write!(f, "Redis Error: {}", msg),
            GameStateError::SerializationError(msg) => write!(f, "Serialization Error: {}", msg),
            GameStateError::ValidationError(msg) => write!(f, "Validation Error: {}", msg),
            GameStateError::NetworkError(msg) => write!(f, "Network Error: {}", msg),
        }
    }
}

impl std::error::Error for GameStateError {}

pub struct StateManager {
    redis_client: RedisClient,
    conflict_resolution_strategy: ConflictResolutionStrategy,
}

impl StateManager {
    pub fn new(redis_client: RedisClient) -> Self {
        StateManager {
            redis_client,
            conflict_resolution_strategy: ConflictResolutionStrategy::LastWriteWins,
        }
    }

    pub fn set_conflict_resolution_strategy(&mut self, strategy: ConflictResolutionStrategy) {
        self.conflict_resolution_strategy = strategy;
    }

    pub async fn store_game_state(&mut self, state: &GameState) -> Result<(), GameStateError> {
        debug!("Storing game state for ID: {} with version: {}", state.id, state.version);
        
        let serialized_state = match serde_json::to_string(state) {
            Ok(s) => s,
            Err(e) => {
                error!("Failed to serialize game state: {}", e);
                return Err(GameStateError::SerializationError(e.to_string()));
            }
        };
        
        let key = format!("game_state:{}", state.id);
        
        if let Err(e) = self.redis_client.set(&key, &serialized_state, None).await {
            error!("Failed to store game state in Redis: {}", e);
            return Err(GameStateError::RedisError(e.to_string()));
        }
        
        // Also store in a sorted set by timestamp for ordered retrieval
        if let Err(e) = self.redis_client.zadd("game_states_by_timestamp", &key, state.timestamp as f64).await {
            warn!("Failed to update game states index: {}", e);
        }
        
        info!("Successfully stored game state for ID: {}", state.id);
        Ok(())
    }

    pub async fn retrieve_game_state(&self, id: &str) -> Result<Option<GameState>, GameStateError> {
        debug!("Retrieving game state for ID: {}", id);
        
        let key = format!("game_state:{}", id);
        let value = match self.redis_client.get(&key).await {
            Ok(v) => v,
            Err(e) => {
                error!("Failed to retrieve game state from Redis: {}", e);
                return Err(GameStateError::RedisError(e.to_string()));
            }
        };
        
        match value {
            Some(serialized_state) => {
                match serde_json::from_str::<GameState>(&serialized_state) {
                    Ok(state) => {
                        debug!("Successfully retrieved game state for ID: {}", id);
                        Ok(Some(state))
                    },
                    Err(e) => {
                        error!("Failed to deserialize game state: {}", e);
                        Err(GameStateError::SerializationError(e.to_string()))
                    }
                }
            },
            None => {
                debug!("No game state found for ID: {}", id);
                Ok(None)
            }
        }
    }

    pub async fn synchronize_state(&mut self, state: GameState) -> Result<GameState, GameStateError> {
        debug!("Synchronizing game state for ID: {}", state.id);
        
        let current_state = self.retrieve_game_state(&state.id).await?;
        
        match current_state {
            Some(existing_state) => {
                let resolved_state = self.resolve_conflict(&existing_state, &state)?;
                self.store_game_state(&resolved_state).await?;
                info!("State synchronized for ID: {}, resolved to version {}", resolved_state.id, resolved_state.version);
                Ok(resolved_state)
            },
            None => {
                self.store_game_state(&state).await?;
                info!("New state stored for ID: {}", state.id);
                Ok(state)
            }
        }
    }

    fn resolve_conflict(&self, existing: &GameState, incoming: &GameState) -> Result<GameState, GameStateError> {
        match &self.conflict_resolution_strategy {
            ConflictResolutionStrategy::LastWriteWins => {
                if incoming.timestamp > existing.timestamp {
                    Ok(incoming.clone())
                } else {
                    Ok(existing.clone())
                }
            },
            ConflictResolutionStrategy::FirstWriteWins => {
                if existing.timestamp <= incoming.timestamp {
                    Ok(existing.clone())
                } else {
                    Ok(incoming.clone())
                }
            },
            ConflictResolutionStrategy::Custom(resolve_fn) => {
                Ok(resolve_fn(existing, incoming))
            }
        }
    }

    pub async fn start_background_tasks(&mut self) -> Result<(), GameStateError> {
        info!("Starting background tasks for state manager");
        
        // Start periodic cleanup task
        let redis_client = self.redis_client.clone();
        task::spawn(async move {
            loop {
                sleep(Duration::from_secs(300)).await; // Run every 5 minutes
                
                if let Err(e) = cleanup_expired_states(&redis_client).await {
                    error!("Background cleanup task failed: {}", e);
                }
            }
        });
        
        Ok(())
    }
}

async fn cleanup_expired_states(client: &RedisClient) -> Result<(), GameStateError> {
    debug!("Running cleanup of expired states");
    
    // This is a simplified example - in practice you'd have actual expiration logic
    // For now we just log that the task ran
    info!("Periodic state cleanup completed");
    
    Ok(())
}