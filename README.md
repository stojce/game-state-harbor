# Game State Harbor

A Redis-backed game state synchronization and persistence system for multiplayer games built in Rust.

## Description

Game State Harbor provides real-time game state management with automatic failover and cross-server synchronization for distributed multiplayer games. It leverages Redis as a backend to ensure consistent and durable game state across multiple servers.

## Features

- Real-time game state synchronization across multiple servers
- Automatic persistence and failover using Redis
- Configurable state replication and conflict resolution

## Installation

1. Ensure you have Rust installed (1.70+ recommended):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. Clone the repository:
   ```bash
   git clone https://github.com/yourusername/game-state-harbor.git
   cd game-state-harbor
   ```

3. Install dependencies:
   ```bash
   cargo build
   ```

## Usage

Start the synchronization service:

```bash
# Make sure Redis is running on localhost:6379
cargo run
```

Example of using the library in your own code:

```rust
use game_state_harbor::{StateManager, SyncService};

// Initialize the synchronization service
let mut sync_service = SyncService::new("redis://127.0.0.1/").await?;

// Create a game state manager
let mut state_manager = StateManager::new("game-123");
```

## Configuration

The service connects to Redis at `redis://127.0.0.1` by default. You can customize this by modifying the connection string when initializing the `SyncService`.