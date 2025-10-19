use crate::database::error::DatabaseError;

pub struct DatabaseConfig {
    pub vendor: DatabaseVendor,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub schema: String,
    pub max_connections: u32,
}

impl DatabaseConfig {
    pub fn new(
        vendor: DatabaseVendor,
        host: Option<String>,
        port: Option<u16>,
        username: String,
        password: String,
        schema: String,
        max_connections: u32,
    ) -> Self {
        let port = port.unwrap_or(Self::default_port(&vendor));
        let host = host.unwrap_or(String::from("localhost"));
        Self {
            vendor,
            host,
            port,
            username,
            password,
            schema,
            max_connections,
        }
    }

    fn default_port(vendor: &DatabaseVendor) -> u16 {
        match vendor {
            DatabaseVendor::Mysql => 3306,
            DatabaseVendor::Postgres => 5432,
            DatabaseVendor::Mongo => 27017,
        }
    }

    pub fn connection_string(&self) -> Result<String, DatabaseError> {
        match self.vendor {
            DatabaseVendor::Mysql => Ok(format!(
                "mysql://{}:{}@{}:{}/{}",
                self.username, self.password, self.host, self.port, self.schema
            )),
            _ => Err(DatabaseError::UnsupportedVendor("Not supported".into())),
        }
    }
}

#[derive(Debug)]
pub struct Schema {
    pub tables: Vec<Table>,
}

#[derive(Debug)]
pub struct Table {
    pub name: String,
    pub columns: Vec<Column>,
}

#[derive(Debug)]
pub struct Column {
    pub name: String,
    pub data_type: String,
    pub max_length: Option<i64>,
    pub nullable: bool,
    pub default_value: Option<String>,
}

pub enum DatabaseVendor {
    Mysql,
    Postgres,
    Mongo,
}
