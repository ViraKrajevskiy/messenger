pub mod models;
pub mod worker;
mod database_controller;

#[tokio::main]
async fn main() -> Result<(), sea_orm::DbErr> {
    let db = database_controller::open_data_base().await?;
    println!("Подключение к базе успешно");

    database_controller::create_users_table(&db).await?;
    database_controller::create_chat_table(&db).await?;
    database_controller::create_message_table(&db).await?;
    database_controller::create_otp_table(&db).await?;

    db.close().await?;
    Ok(())
}