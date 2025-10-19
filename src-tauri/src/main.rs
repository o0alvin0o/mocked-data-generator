// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use crate::database::connection::Database;
use crate::database::traits::{DatabaseOperation, InspectSchema};
use crate::model::database::DatabaseConfig;
use crate::model::database::DatabaseVendor::Mysql;
use anyhow::{Context, Result};
use std::error::Error;

mod database;
mod model;

#[tokio::main]
async fn main() -> Result<()> {
    let config = DatabaseConfig::new(
        Mysql,
        None,
        None,
        "root".into(),
        "root".into(),
        "devices_db".into(),
        1,
    );

    let db = Database::connect(config)
        .await
        .context("Failed to connect to database")?;

    let schema = db
        .inspect("devices_db")
        .await
        .context("Cannot inspect schema")?;

    println!("{:#?}", schema);
    Ok(())
}
