use redis::{Client, Connection, RedisResult};
use std::env;

pub struct GameRedisClient {
    client: Client,
    connection: Option<Connection>,
}

impl GameRedisClient {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let redis_url = env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1/".to_string());
        let client = Client::open(redis_url.as_str())?;
        Ok(GameRedisClient {
            client,
            connection: None,
        })
    }

    pub fn connect(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.connection = Some(self.client.get_connection()?);
        Ok(())
    }

    pub fn get_connection(&mut self) -> Result<&mut Connection, Box<dyn std::error::Error>> {
        if self.connection.is_none() {
            self.connect()?;
        }
        Ok(self.connection.as_mut().unwrap())
    }

    pub fn set_game_state(&mut self, key: &str, value: &str) -> RedisResult<()> {
        let conn = self.get_connection().unwrap();
        redis::cmd("SET").arg(key).arg(value).execute(conn);
        Ok(())
    }

    pub fn get_game_state(&mut self, key: &str) -> RedisResult<String> {
        let conn = self.get_connection().unwrap();
        redis::cmd("GET").arg(key).query(conn)
    }
}
