use sea_orm::entity::prelude::*;
use uuid::Uuid;

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "chat")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub user_a: Uuid,
    pub user_b: Uuid,
    pub state: String,
    pub created_at: DateTimeUtc,

    #[sea_orm(has_many)]
    pub messages: HasMany<super::message_models::Entity>,
    #[sea_orm(has_many)]
    pub participants: HasMany<super::chat_participant_models::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}


#[derive(Debug, Clone)]
pub enum ChatState {
    Active,
    Archived,
    Deleted,
}

