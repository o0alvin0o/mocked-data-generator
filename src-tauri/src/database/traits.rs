use crate::database::error::DatabaseError;
use crate::model::database::Schema;
use crate::model::generation::{GenerationConfig, GenerationStats};
use async_trait::async_trait;

#[async_trait]
pub trait DatabaseOperation: InspectSchema + DataGenerator {
    async fn test_connection(&self) -> Result<(), DatabaseError>;
}

#[async_trait]
pub trait InspectSchema: Send + Sync {
    async fn inspect(&self, schema_name: &str) -> Result<Schema, DatabaseError>;
}

#[async_trait]
pub trait DataGenerator {
    async fn generate_data(
        &self,
        config: &GenerationConfig,
        num_records: u32,
    ) -> Result<GenerationStats, DatabaseError>;
}
