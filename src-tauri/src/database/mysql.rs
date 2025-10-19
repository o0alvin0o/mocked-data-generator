use crate::database::traits::{DataGenerator, DatabaseOperation, InspectSchema};
use crate::model::database::{Column, DatabaseConfig, Schema, Table};
use crate::model::generation::{GenerationConfig, GenerationStats};
use async_trait::async_trait;
use sqlx::mysql::{MySqlPool, MySqlPoolOptions};
use std::error::Error;
use crate::database::error::DatabaseError;

pub struct MySqlDatabase {
    pool: MySqlPool,
    config: DatabaseConfig,
}

impl MySqlDatabase {
    pub async fn new(config: DatabaseConfig) -> Result<Self, DatabaseError> {
        let connection_string = config.connection_string()?;
        let pool = MySqlPoolOptions::new()
            .max_connections(config.max_connections)
            .min_connections(1)
            .acquire_timeout(std::time::Duration::from_secs(30))
            .idle_timeout(std::time::Duration::from_secs(600))
            .max_lifetime(std::time::Duration::from_secs(1800))
            .connect(&connection_string)
            .await?;

        Ok(Self { pool, config })
    }
}

#[derive(sqlx::FromRow, Debug)]
struct ColumnMetadata {
    column_name: String, // varchar(64)
    data_type: String, // longtext
    column_type: String, // mediumtext
    is_nullable: String, // varchar(3): YES, NO
    column_default: Option<String>, // text
    character_maximum_length: Option<i64>, // bigint
    character_set_name: Option<String>, // varchar(64)
    collation_name: Option<String>, // varchar(64)
    numeric_precision: Option<u64>, // bigint unsigned
    numeric_scale: Option<u64>, // bigint unsigned
    column_key: String, // enum('','PRI','UNI','MUL')
    extra: String, // varchar(256)
    column_comment: String, //text
}

impl ColumnMetadata {
    fn to_model(self) -> Column {
        let nullable = if self.is_nullable == "YES" {true} else {false};
        Column {
            name: self.column_name,
            data_type: self.data_type,
            max_length: self.character_maximum_length,
            nullable,
            default_value: self.column_default
        }
    }
}

#[async_trait]
impl InspectSchema for MySqlDatabase {
    async fn inspect(&self, schema_name: &str) -> Result<Schema, DatabaseError> {
        let tables: Vec<(String,)> = sqlx::query_as(
            "SELECT CAST(TABLE_NAME AS CHAR) FROM information_schema.TABLES where TABLE_SCHEMA =?")
            .bind(schema_name)
            .fetch_all(&self.pool)
            .await?;
        let tables: Vec<Table> = tables.into_iter()
            .map(|(table_name,)| async move {
                let mysql_columns: Vec<ColumnMetadata> = sqlx::query_as(
                    "SELECT
                        COLUMN_NAME as column_name,
                        CAST(DATA_TYPE AS CHAR) as data_type,
                        CAST(COLUMN_TYPE as CHAR) as column_type,
                        IS_NULLABLE as is_nullable,
                        CAST(COLUMN_DEFAULT as CHAR) as column_default,
                        CHARACTER_MAXIMUM_LENGTH as character_maximum_length,
                        CHARACTER_SET_NAME as character_set_name,
                        COLLATION_NAME as collation_name,
                        NUMERIC_PRECISION as numeric_precision,
                        NUMERIC_SCALE as numeric_scale,
                        CAST(COLUMN_KEY as CHAR) as column_key,
                        EXTRA as extra,
                        CAST(COLUMN_COMMENT as CHAR) as column_comment
                    FROM information_schema.COLUMNS
                    WHERE TABLE_SCHEMA = ? AND TABLE_NAME = ?")
                    .bind(&schema_name)
                    .bind(&table_name)
                    .fetch_all(&self.pool).await?;

                let columns: Vec<Column> = mysql_columns
                    .into_iter()
                    .map(ColumnMetadata::to_model)
                    .collect();
                Ok::<Table, sqlx::Error>(Table {
                    name: table_name,
                    columns
                })
            })
            .collect();
        let tables = futures::future::try_join_all(tables).await?;

        let schema = Schema {
            tables
        };
        Ok(schema)
    }
}

#[async_trait]
impl DataGenerator for MySqlDatabase {
    async fn generate_data(
        &self,
        _config: &GenerationConfig,
        _num_records: u32,
    ) -> Result<GenerationStats, DatabaseError> {
        Ok(GenerationStats::new())
    }
}

#[async_trait]
impl DatabaseOperation for MySqlDatabase {
    async fn test_connection(&self) -> Result<(), DatabaseError> {
        sqlx::query("SELECT 1").execute(&self.pool).await?;
        Ok(())
    }
}
