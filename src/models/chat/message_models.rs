use uuid::Uuid;
use sea_orm::entity::prelude::*;

#[derive(Debug,Clone)]
pub enum MessageStatus{
    Sent,
    Delivered,
    Read,
    Unread,
}

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "message")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub chat_id: Uuid,
    pub sender: Uuid,
    pub title: String,
    pub created_at: DateTimeUtc,
    pub status: String,

    #[sea_orm(belongs_to, from = "chat_id", to = "id")]
    pub chat: BelongsTo<super::chat_models::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}