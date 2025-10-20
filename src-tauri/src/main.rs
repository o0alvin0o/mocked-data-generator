// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod database;
mod model;

use anyhow::{Context, Result};
use database::Database;
use database::{DatabaseOperation, InspectSchema};
use model::DatabaseConfig;
use model::DatabaseVendor::Mysql;

#[tokio::main]
async fn main() -> Result<()> {
    let config = DatabaseConfig::new(Mysql, "root", "root", "devices_db");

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
