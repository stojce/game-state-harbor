use redis::{Client, Connection, RedisResult};
use std::time::Duration;

pub struct RedisClient {
    client: Client,
    connection: Option<Connection>,
}

impl RedisClient {
    pub fn new(redis_url: &str) -> RedisResult<Self> {
        let client = Client::open(redis_url)?;
        Ok(RedisClient {
            client,
            connection: None,
        })
    }

    pub fn connect(&mut self) -> RedisResult<()> {
        self.connection = Some(self.client.get_connection()?);
        Ok(())
    }

    pub fn get_connection(&mut self) -> RedisResult<&mut Connection> {
        if self.connection.is_none() {
            self.connect()?;
        }
        match self.connection.as_mut() {
            Some(conn) => Ok(conn),
            None => Err((redis::ErrorKind::IoError, "Failed to establish connection").into()),
        }
    }

    pub fn set<T: redis::ToRedisArgs>(&mut self, key: &str, value: T) -> RedisResult<()> {
        let conn = self.get_connection()?;
        redis::cmd("SET").arg(key).arg(value).execute(conn);
        Ok(())
    }

    pub fn get<T: redis::FromRedisValue>(&mut self, key: &str) -> RedisResult<T> {
        let conn = self.get_connection()?;
        redis::cmd("GET").arg(key).query(conn)
    }

    pub fn exists(&mut self, key: &str) -> RedisResult<bool> {
        let conn = self.get_connection()?;
        let result: i32 = redis::cmd("EXISTS").arg(key).query(conn)?;
        Ok(result == 1)
    }

    pub fn delete(&mut self, key: &str) -> RedisResult<()> {
        let conn = self.get_connection()?;
        redis::cmd("DEL").arg(key).execute(conn);
        Ok(())
    }
}