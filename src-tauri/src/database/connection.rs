use crate::database::connection::Database::MySql;
use crate::database::mysql::MySqlDatabase;
use crate::database::traits::{DataGenerator, DatabaseOperation, InspectSchema};
use crate::model::database::{DatabaseConfig, DatabaseVendor, Schema};
use std::error::Error;
use async_trait::async_trait;
use crate::database::error::DatabaseError;
use crate::model::generation::{GenerationConfig, GenerationStats};

pub enum Database {
    MySql(MySqlDatabase),
    Postgres,
    Mongo,
}

impl Database {
    pub async fn connect(config: DatabaseConfig) -> Result<Self, DatabaseError> {
        match config.vendor {
            DatabaseVendor::Mysql => {
                let db = MySqlDatabase::new(config).await?;
                Ok(MySql(db))
            }
            _ => Err(DatabaseError::UnsupportedVendor("Not known".into())),
        }
    }
}

#[async_trait]
impl InspectSchema for Database {
    async fn inspect(&self, schema_name: &str) -> Result<Schema, DatabaseError> {
        match self {
            MySql(db) => db.inspect(schema_name).await,
            _ => Err(DatabaseError::UnsupportedVendor("Not supported".into())),
        }
    }
}

#[async_trait]
impl DataGenerator for Database {
    async fn generate_data(&self, config: &GenerationConfig, num_records: u32) -> Result<GenerationStats, DatabaseError> {
        match self {
            MySql(db) => db.generate_data(config, num_records).await,
            _ => Err(DatabaseError::UnsupportedVendor("Not supported".into())),
        }
    }
}

#[async_trait]
impl DatabaseOperation for Database {
    async fn test_connection(&self) -> Result<(), DatabaseError> {
        match self {
            MySql(db) => db.test_connection().await,
            _ => Err(DatabaseError::UnsupportedVendor("Not supported".into())),
        }
    }
}
