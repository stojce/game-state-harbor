use game_state_harbor::{StateManager, SyncService};
use log::info;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();

    info!("Starting Game State Harbor...");

    // Initialize Redis connection
    let mut sync_service = SyncService::new("redis://127.0.0.1/").await?;
    
    // Create a sample game state
    let mut state_manager = StateManager::new("game-123");
    
    // Example usage
    println!("Game State Harbor initialized successfully!");
    println!("Ready to synchronize game states using Redis backend");
    
    // Start synchronization service
    tokio::spawn(async move {
        if let Err(e) = sync_service.run().await {
            eprintln!("Sync service error: {}", e);
        }
    });
    
    // Keep the program running
    tokio::signal::ctrl_c().await?;
    println!("Shutting down...");
    
    Ok(())
}