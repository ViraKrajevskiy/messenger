use std::path::Path;
use std::env;
use rusqlite::{Connection, Result};
use sea_orm::{ConnectionTrait,Database, DatabaseConnection, DbErr, DbBackend, Schema};

pub fn database_check() {
    let is_present = Path::new("messenger.db").is_file();
    let path = env::current_dir();
    println!("The current directory is {}", path.expect("Could not read the current directory").display());
    if !is_present {
        println!("File not found");
    } else {
        println!("File found");
    }
}

pub async fn open_data_base() -> Result<DatabaseConnection, DbErr> {
    Database::connect("sqlite://messenger.db?mode=rwc").await

}

pub async fn create_users_table(db: &DatabaseConnection) -> Result<(), DbErr> {
    let schema = Schema::new(DbBackend::Sqlite);
    let mut table = schema.create_table_from_entity(
        crate::models::base_models::user_models::Entity
    );
    table.if_not_exists();

    db.execute(&table).await?;
    Ok(())
}

pub async fn create_chat_table(db: &DatabaseConnection) -> Result<(), DbErr>{
    let schema = Schema::new(DbBackend::Sqlite);
    let mut table = schema.create_table_from_entity(
        crate::models::chat::chat_models::Entity
    );

    table.if_not_exists();

    db.execute(&table).await?;
    Ok(())
}

pub async fn create_message_table(db: &DatabaseConnection) -> Result<(), DbErr>{
    let schema = Schema::new(DbBackend::Sqlite);
    let mut table = schema.create_table_from_entity(
        crate::models::chat::message_models::Entity
    );
    table.if_not_exists();
    db.execute(&table).await?;
    Ok(())
}

pub async fn create_otp_table(db: &DatabaseConnection) -> Result<(), DbErr>{
    let schema = Schema::new(DbBackend::Sqlite);
    let mut table = schema.create_table_from_entity(
        crate::models::tokens::otp_model::Entity
    );
    table.if_not_exists();
    db.execute(&table).await?;
    Ok(())
}