use crate::database::error::DatabaseError;

pub struct DatabaseConfig {
    pub vendor: DatabaseVendor,
    pub host: String,
    pub port: u16,
    username: String,
    password: String,
    pub schema: String,
    pub max_connections: u32,
}

impl DatabaseConfig {
    pub fn new(
        vendor: DatabaseVendor,
        username: impl Into<String>,
        password: impl Into<String>,
        schema: impl Into<String>,
    ) -> Self {
        Self {
            vendor,
            port: Self::default_port(&vendor),
            host: "localhost".into(),
            username: username.into(),
            password: password.into(),
            schema: schema.into(),
            max_connections: 5,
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

    pub fn builder(vendor: DatabaseVendor) -> DatabaseConfigBuilder {
        DatabaseConfigBuilder::new(vendor)
    }

    pub fn username(&self) -> &str {
        &self.username
    }

    pub fn password(&self) -> &str {
        &self.password
    }
}

pub struct DatabaseConfigBuilder {
    vendor: DatabaseVendor,
    host: String,
    port: Option<u16>,
    username: Option<String>,
    password: Option<String>,
    schema: Option<String>,
    max_connections: u32,
}

impl DatabaseConfigBuilder {
    fn new(vendor: DatabaseVendor) -> Self {
        Self {
            vendor,
            host: "localhost".into(),
            port: None,
            username: None,
            password: None,
            schema: None,
            max_connections: 5,
        }
    }

    pub fn host(mut self, host: impl Into<String>) -> Self {
        self.host = host.into();
        self
    }

    pub fn port(mut self, port: impl Into<u16>) -> Self {
        self.port = Some(port.into());
        self
    }

    pub fn username(mut self, username: impl Into<String>) -> Self {
        self.username = Some(username.into());
        self
    }

    pub fn password(mut self, password: impl Into<String>) -> Self {
        self.password = Some(password.into());
        self
    }

    pub fn schema(mut self, schema: impl Into<String>) -> Self {
        self.schema = Some(schema.into());
        self
    }

    pub fn max_connections(mut self, max: u32) -> Self {
        self.max_connections = max;
        self
    }

    pub fn build(self) -> Result<DatabaseConfig, DatabaseError> {
        let username = self
            .username
            .ok_or_else(|| DatabaseError::InvalidConfig("username required".into()))?;
        let password = self
            .password
            .ok_or_else(|| DatabaseError::InvalidConfig("password required".into()))?;
        let schema = self
            .schema
            .ok_or_else(|| DatabaseError::InvalidConfig("schema required".into()))?;

        let port = self
            .port
            .unwrap_or_else(|| DatabaseConfig::default_port(&self.vendor));

        Ok(DatabaseConfig {
            vendor: self.vendor,
            host: self.host,
            port,
            username,
            password,
            schema,
            max_connections: self.max_connections,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Schema {
    pub name: String,
    pub tables: Vec<Table>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    pub name: String,
    pub columns: Vec<Column>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    pub name: String,
    pub data_type: String,
    pub max_length: Option<i64>,
    pub nullable: bool,
    pub default_value: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatabaseVendor {
    Mysql,
    Postgres,
    Mongo,
}
