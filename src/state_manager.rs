use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Represents the current state of a game session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameState {
    pub id: String,
    pub players: HashMap<String, PlayerState>,
    pub entities: HashMap<String, EntityState>,
    pub timestamp: u64,
    pub version: u64,
}

impl Default for GameState {
    fn default() -> Self {
        Self {
            id: String::new(),
            players: HashMap::new(),
            entities: HashMap::new(),
            timestamp: 0,
            version: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerState {
    pub id: String,
    pub position: [f32; 3],
    pub health: f32,
    pub rotation: [f32; 3],
    pub last_updated: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityState {
    pub id: String,
    pub position: [f32; 3],
    pub entity_type: String,
    pub last_updated: u64,
}

/// Manages game state operations including updates, persistence, and synchronization
pub struct StateManager {
    pub state: GameState,
}

impl StateManager {
    pub fn new(game_id: &str) -> Self {
        Self {
            state: GameState {
                id: game_id.to_string(),
                ..Default::default()
            },
        }
    }

    /// Updates player state in the current game state
    pub fn update_player(&mut self, player_state: PlayerState) {
        self.state.players.insert(player_state.id.clone(), player_state);
        self.state.timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        self.state.version += 1;
    }

    /// Updates entity state in the current game state
    pub fn update_entity(&mut self, entity_state: EntityState) {
        self.state.entities.insert(entity_state.id.clone(), entity_state);
        self.state.timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        self.state.version += 1;
    }

    /// Merges another game state into this one, resolving conflicts
    pub fn merge_state(&mut self, other: &GameState) {
        // Simple conflict resolution: take newer values
        if other.timestamp > self.state.timestamp {
            for (id, player) in &other.players {
                if player.last_updated > self.state.players.get(id).map_or(0, |p| p.last_updated) {
                    self.state.players.insert(id.clone(), player.clone());
                }
            }
        } else {
            for (id, player) in &other.players {
                if !self.state.players.contains_key(id) {
                    self.state.players.insert(id.clone(), player.clone());
                }
            }
        }

        // Update timestamp and version
        self.state.timestamp = std::cmp::max(self.state.timestamp, other.timestamp);
        self.state.version = std::cmp::max(self.state.version, other.version) + 1;
    }
}